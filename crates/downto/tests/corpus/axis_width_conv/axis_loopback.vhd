library ieee;
use ieee.std_logic_1164.all;

-- A wide stream is narrowed, passed through, and widened again.
entity axis_loopback is
  generic (
    WIDE_BYTES   : positive := 8;
    NARROW_BYTES : positive := 2
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    s_tdata  : in  std_ulogic_vector(8 * WIDE_BYTES - 1 downto 0);
    s_tlast  : in  std_ulogic;
    s_tvalid : in  std_ulogic;
    s_tready : out std_ulogic;
    m_tdata  : out std_ulogic_vector(8 * WIDE_BYTES - 1 downto 0);
    m_tkeep  : out std_ulogic_vector(WIDE_BYTES - 1 downto 0);
    m_tlast  : out std_ulogic;
    m_tvalid : out std_ulogic;
    m_tready : in  std_ulogic
  );
end entity axis_loopback;

architecture structural of axis_loopback is
  type narrow_t is record
    data  : std_ulogic_vector(8 * NARROW_BYTES - 1 downto 0);
    keep  : std_ulogic_vector(NARROW_BYTES - 1 downto 0);
    last  : std_ulogic;
    valid : std_ulogic;
    ready : std_ulogic;
  end record;
  type narrow_array is array (0 to 1) of narrow_t;
  signal hop : narrow_array;
begin
  down : entity work.axis_width_conv
    generic map (IN_BYTES => WIDE_BYTES, OUT_BYTES => NARROW_BYTES)
    port map (
      clk => clk, rst => rst,
      s_tdata => s_tdata, s_tkeep => (others => '1'), s_tlast => s_tlast,
      s_tvalid => s_tvalid, s_tready => s_tready,
      m_tdata => hop(0).data, m_tkeep => hop(0).keep, m_tlast => hop(0).last,
      m_tvalid => hop(0).valid, m_tready => hop(0).ready);

  same : entity work.axis_width_conv
    generic map (NARROW_BYTES, NARROW_BYTES)
    port map (
      clk, rst,
      hop(0).data, hop(0).keep, hop(0).last, hop(0).valid, hop(0).ready,
      hop(1).data, hop(1).keep, hop(1).last, hop(1).valid, hop(1).ready);

  up : entity work.axis_width_conv
    generic map (IN_BYTES => NARROW_BYTES, OUT_BYTES => WIDE_BYTES)
    port map (
      clk => clk, rst => rst,
      s_tdata => hop(1).data, s_tkeep => hop(1).keep, s_tlast => hop(1).last,
      s_tvalid => hop(1).valid, s_tready => hop(1).ready,
      m_tdata => m_tdata, m_tkeep => m_tkeep, m_tlast => m_tlast,
      m_tvalid => m_tvalid, m_tready => m_tready);
end architecture structural;
