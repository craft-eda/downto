-- A synchronous stream FIFO with ready/valid handshakes on both sides, a
-- `last` flag and a small user field per beat, and a count of complete
-- packets currently stored.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity stream_fifo is
  generic (
    WIDTH      : positive := 16;
    USER_BITS  : positive := 3;
    DEPTH_LOG2 : positive := 3
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    -- Upstream.
    s_valid   : in  std_ulogic;
    s_ready   : out std_ulogic;
    s_data    : in  std_ulogic_vector(WIDTH - 1 downto 0);
    s_user    : in  std_ulogic_vector(USER_BITS - 1 downto 0);
    s_last    : in  std_ulogic;
    -- Downstream.
    m_valid   : out std_ulogic;
    m_ready   : in  std_ulogic;
    m_data    : out std_ulogic_vector(WIDTH - 1 downto 0);
    m_user    : out std_ulogic_vector(USER_BITS - 1 downto 0);
    m_last    : out std_ulogic;
    -- Status.
    level     : out unsigned(DEPTH_LOG2 downto 0);
    packets   : out unsigned(DEPTH_LOG2 downto 0)
  );
end entity stream_fifo;

architecture rtl of stream_fifo is
  constant DEPTH     : positive := 2 ** DEPTH_LOG2;
  constant ROW_WIDTH : positive := WIDTH + USER_BITS + 1;

  subtype row_t is std_ulogic_vector(ROW_WIDTH - 1 downto 0);
  type storage_t is array (0 to DEPTH - 1) of row_t;

  signal storage     : storage_t;
  signal wr_ptr      : unsigned(DEPTH_LOG2 - 1 downto 0) := (others => '0');
  signal rd_ptr      : unsigned(DEPTH_LOG2 - 1 downto 0) := (others => '0');
  signal fill        : unsigned(DEPTH_LOG2 downto 0)     := (others => '0');
  signal whole       : unsigned(DEPTH_LOG2 downto 0)     := (others => '0');
  signal push, pop   : boolean;
  signal head        : row_t;

  function pack (data : std_ulogic_vector; user : std_ulogic_vector; last : std_ulogic)
    return row_t is
  begin
    return last & user & data;
  end function pack;
begin
  s_ready <= '1' when fill < DEPTH else '0';
  m_valid <= '1' when fill > 0 else '0';

  push <= s_valid = '1' and fill < DEPTH;
  pop  <= m_ready = '1' and fill > 0;

  head   <= storage(to_integer(rd_ptr));
  m_data <= head(WIDTH - 1 downto 0);
  m_user <= head(WIDTH + USER_BITS - 1 downto WIDTH);
  m_last <= head(ROW_WIDTH - 1);

  level   <= fill;
  packets <= whole;

  regs : process (clk) is
    variable fill_next  : unsigned(fill'range);
    variable whole_next : unsigned(whole'range);
  begin
    if rising_edge(clk) then
      if rst = '1' then
        wr_ptr <= (others => '0');
        rd_ptr <= (others => '0');
        fill   <= (others => '0');
        whole  <= (others => '0');
      else
        fill_next  := fill;
        whole_next := whole;
        if push then
          storage(to_integer(wr_ptr)) <= pack(s_data, s_user, s_last);
          wr_ptr    <= wr_ptr + 1;
          fill_next := fill_next + 1;
          if s_last = '1' then
            whole_next := whole_next + 1;
          end if;
        end if;
        if pop then
          rd_ptr    <= rd_ptr + 1;
          fill_next := fill_next - 1;
          if head(ROW_WIDTH - 1) = '1' then
            whole_next := whole_next - 1;
          end if;
        end if;
        fill  <= fill_next;
        whole <= whole_next;
      end if;
    end if;
  end process regs;

  -- The packet count never exceeds the fill level.
  assert rst = '1' or whole <= fill
    report "stream_fifo: more packets than beats" severity failure;
end architecture rtl;
