library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.fifo_pkg.all;

entity fifo_sync is
  generic (
    WIDTH       : positive    := 32;
    DEPTH       : positive    := 16;
    MODE        : read_mode_t := STANDARD;
    AFULL_PCT   : natural     := 75;
    AEMPTY_PCT  : natural     := 25
  );
  port (
    clk          : in  std_ulogic;
    rst          : in  std_ulogic;
    wr_en        : in  std_ulogic;
    wr_data      : in  std_ulogic_vector(WIDTH - 1 downto 0);
    rd_en        : in  std_ulogic;
    rd_data      : out std_ulogic_vector(WIDTH - 1 downto 0);
    rd_valid     : out std_ulogic;
    full         : out std_ulogic;
    empty        : out std_ulogic;
    almost_full  : out std_ulogic;
    almost_empty : out std_ulogic;
    level        : out unsigned(clog2(DEPTH + 1) - 1 downto 0)
  );
end entity fifo_sync;

architecture rtl of fifo_sync is
  constant ADDR_BITS : natural := clog2(DEPTH);
  constant AFULL     : natural := threshold(DEPTH, AFULL_PCT);
  constant AEMPTY    : natural := threshold(DEPTH, AEMPTY_PCT);

  type storage_t is array (0 to DEPTH - 1) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal storage : storage_t;
  signal wr_ptr, rd_ptr : natural range 0 to DEPTH - 1;
  signal count  : natural range 0 to DEPTH;
  signal do_wr, do_rd : boolean;
  signal head   : std_ulogic_vector(WIDTH - 1 downto 0);

  function advance(p : natural) return natural is
  begin
    if p = DEPTH - 1 then
      return 0;
    end if;
    return p + 1;
  end function;
begin
  assert AEMPTY < AFULL and AFULL <= DEPTH
    report "inconsistent thresholds for depth " & integer'image(DEPTH)
    severity failure;

  do_wr <= wr_en = '1' and count < DEPTH;
  do_rd <= rd_en = '1' and count > 0;
  head  <= storage(rd_ptr);

  pointers : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        wr_ptr <= 0;
        rd_ptr <= 0;
        count  <= 0;
      else
        if do_wr then
          storage(wr_ptr) <= wr_data;
          wr_ptr <= advance(wr_ptr);
        end if;
        if do_rd then
          rd_ptr <= advance(rd_ptr);
        end if;
        if do_wr and not do_rd then
          count <= count + 1;
        elsif do_rd and not do_wr then
          count <= count - 1;
        end if;
      end if;
    end if;
  end process pointers;

  read_port : if MODE = FWFT generate
    rd_data  <= head;
    rd_valid <= '1' when count > 0 else '0';
  elsif reg : MODE = REGISTERED generate
    signal held : std_ulogic_vector(WIDTH - 1 downto 0);
    signal fresh : std_ulogic;
  begin
    process (clk) is
    begin
      if rising_edge(clk) then
        fresh <= '1' when do_rd else '0';
        if do_rd then
          held <= head;
        end if;
      end if;
    end process;
    rd_data  <= held;
    rd_valid <= fresh;
  else plain : generate
    process (clk) is
    begin
      if rising_edge(clk) then
        rd_valid <= '0';
        if do_rd then
          rd_data  <= head;
          rd_valid <= '1';
        end if;
      end if;
    end process;
  end generate read_port;

  full         <= '1' when count = DEPTH else '0';
  empty        <= '1' when count = 0 else '0';
  almost_full  <= '1' when count >= AFULL else '0';
  almost_empty <= '1' when count <= AEMPTY else '0';
  level        <= to_unsigned(count, level'length);
end architecture rtl;
