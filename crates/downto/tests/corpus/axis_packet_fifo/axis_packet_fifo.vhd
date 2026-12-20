-- Store-and-forward AXI4-Stream packet FIFO. A packet becomes visible at the
-- output only once its last beat is written; a packet whose last beat
-- carries user = '1' is discarded by rewinding the write pointer.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library axis_lib;
use axis_lib.axis_pkg.all;

entity axis_packet_fifo is
  generic (
    DATA_W : positive := 32;
    DEPTH  : positive := 64
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    s_beat   : in  beat_t(data(DATA_W - 1 downto 0), keep(DATA_W / 8 - 1 downto 0));
    s_valid  : in  std_ulogic;
    s_ready  : out std_ulogic;
    m_beat   : out beat_t(data(DATA_W - 1 downto 0), keep(DATA_W / 8 - 1 downto 0));
    m_valid  : out std_ulogic;
    m_ready  : in  std_ulogic;
    packets  : out natural;
    dropped  : out natural
  );
end entity axis_packet_fifo;

architecture rtl of axis_packet_fifo is
  constant ADDR_W : natural := log2_ceil(DEPTH);
  constant WORD_W : positive := packed_width(DATA_W);
  subtype ptr_t is unsigned(ADDR_W downto 0);
  type memory_t is array (0 to 2 ** ADDR_W - 1) of std_ulogic_vector(WORD_W - 1 downto 0);

  signal memory    : memory_t;
  signal wr_ptr    : ptr_t := (others => '0');
  signal wr_commit : ptr_t := (others => '0');
  signal rd_ptr    : ptr_t := (others => '0');
  signal ready     : std_ulogic;
  signal out_valid : std_ulogic := '0';
  signal n_packets : natural := 0;
  signal n_dropped : natural := 0;

  function index(ptr : ptr_t) return natural is
  begin
    return to_integer(ptr(ADDR_W - 1 downto 0));
  end function index;
begin
  assert 2 ** ADDR_W = DEPTH report "DEPTH must be a power of two" severity failure;

  ready   <= '1' when wr_ptr - rd_ptr < DEPTH else '0';
  s_ready <= ready;
  m_valid <= out_valid;
  packets <= n_packets;
  dropped <= n_dropped;

  write_side : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        wr_ptr    <= (others => '0');
        wr_commit <= (others => '0');
        n_packets <= 0;
        n_dropped <= 0;
      elsif s_valid = '1' and ready = '1' then
        memory(index(wr_ptr)) <= pack(s_beat);
        if s_beat.last = '0' then
          wr_ptr <= wr_ptr + 1;
        elsif s_beat.user = '1' then
          wr_ptr    <= wr_commit;
          n_dropped <= n_dropped + 1;
        else
          wr_ptr    <= wr_ptr + 1;
          wr_commit <= wr_ptr + 1;
          n_packets <= n_packets + 1;
        end if;
      end if;
    end if;
  end process write_side;

  read_side : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        rd_ptr    <= (others => '0');
        out_valid <= '0';
      elsif out_valid = '0' or m_ready = '1' then
        if rd_ptr /= wr_commit then
          m_beat    <= unpack(memory(index(rd_ptr)), DATA_W);
          rd_ptr    <= rd_ptr + 1;
          out_valid <= '1';
        else
          out_valid <= '0';
        end if;
      end if;
    end if;
  end process read_side;
end architecture rtl;
