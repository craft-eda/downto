library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.cache_pkg.all;

entity cache_dm is
  generic (
    ADDR_BITS      : positive := 32;
    WORD_BYTES     : positive := 4;
    LINE_WORDS     : positive := 8;
    CAPACITY_BYTES : positive := 4096
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    req       : in  std_ulogic;
    we        : in  std_ulogic;
    addr      : in  unsigned(ADDR_BITS - 1 downto 0);
    wdata     : in  std_ulogic_vector(8 * WORD_BYTES - 1 downto 0);
    rdata     : out std_ulogic_vector(8 * WORD_BYTES - 1 downto 0);
    hit       : out std_ulogic;
    -- Refill interface: one whole line per transfer.
    fill_req  : out std_ulogic;
    fill_addr : out unsigned(ADDR_BITS - 1 downto 0);
    fill_ack  : in  std_ulogic;
    fill_data : in  std_ulogic_vector(8 * WORD_BYTES * LINE_WORDS - 1 downto 0)
  );
end entity cache_dm;

architecture rtl of cache_dm is
  constant G : geometry_t := (
    addr_bits  => ADDR_BITS,
    word_bytes => WORD_BYTES,
    line_words => LINE_WORDS,
    lines      => lines_for(CAPACITY_BYTES, LINE_WORDS, WORD_BYTES));

  constant OFFSET : natural := offset_bits(G);
  constant INDEX  : natural := index_bits(G);
  constant TAG    : natural := tag_bits(G);
  constant WORD_LSB : natural := log2(WORD_BYTES);

  subtype word_t is std_ulogic_vector(8 * WORD_BYTES - 1 downto 0);
  subtype tag_t is unsigned(TAG - 1 downto 0);
  type line_t is array (0 to LINE_WORDS - 1) of word_t;
  -- Two-dimensional byte-enable bookkeeping: per line, per word, dirty bits.
  type dirty_t is array (0 to G.lines - 1, 0 to LINE_WORDS - 1) of boolean;
  type data_t is array (0 to G.lines - 1) of line_t;
  type tags_t is array (0 to G.lines - 1) of tag_t;

  signal data_ram : data_t;
  signal tags     : tags_t;
  signal valid    : std_ulogic_vector(0 to G.lines - 1);
  signal dirty    : dirty_t;
  signal missing  : boolean;

  alias addr_tag    : unsigned(TAG - 1 downto 0) is addr(ADDR_BITS - 1 downto ADDR_BITS - TAG);
  alias addr_index  : unsigned(INDEX - 1 downto 0) is addr(OFFSET + INDEX - 1 downto OFFSET);
  alias addr_word   : unsigned(OFFSET - WORD_LSB - 1 downto 0) is addr(OFFSET - 1 downto WORD_LSB);

  function unpack(flat : std_ulogic_vector) return line_t is
    variable l : line_t;
    alias f : std_ulogic_vector(flat'length - 1 downto 0) is flat;
  begin
    for w in l'range loop
      l(w) := f(word_t'length * (w + 1) - 1 downto word_t'length * w);
    end loop;
    return l;
  end function;
begin
  assert capacity(G) = CAPACITY_BYTES and TAG > 0
    report "cache geometry: " & integer'image(G.lines) & " lines, tag " & integer'image(TAG)
    severity failure;

  lookup : process (all) is
    variable i : natural range 0 to G.lines - 1;
  begin
    i       := to_integer(addr_index);
    missing <= req = '1' and (valid(i) = '0' or tags(i) /= addr_tag);
    hit     <= '1' when req = '1' and valid(i) = '1' and tags(i) = addr_tag else '0';
    rdata   <= data_ram(i)(to_integer(addr_word));
  end process lookup;

  update : process (clk) is
    variable i : natural range 0 to G.lines - 1;
    variable w : natural range 0 to LINE_WORDS - 1;
  begin
    if rising_edge(clk) then
      i := to_integer(addr_index);
      w := to_integer(addr_word);
      if rst = '1' then
        valid    <= (others => '0');
        dirty    <= (others => (others => false));
        fill_req <= '0';
      elsif missing then
        fill_req  <= '1';
        fill_addr <= addr(ADDR_BITS - 1 downto OFFSET) & (OFFSET - 1 downto 0 => '0');
        if fill_ack = '1' then
          data_ram(i) <= unpack(fill_data);
          tags(i)     <= addr_tag;
          valid(i)    <= '1';
          fill_req    <= '0';
          for k in 0 to LINE_WORDS - 1 loop
            dirty(i, k) <= false;
          end loop;
        end if;
      elsif req = '1' and we = '1' then
        data_ram(i)(w) <= wdata;
        dirty(i, w)    <= true;
      end if;
    end if;
  end process update;
end architecture rtl;
