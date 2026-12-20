library ieee;
use ieee.std_logic_1164.all;
library bus_lib;
use bus_lib.axi_lite_pkg.all;

entity axi_lite_regs_tb is
end entity axi_lite_regs_tb;

architecture sim of axi_lite_regs_tb is
  signal clk   : std_ulogic := '0';
  signal rst_n : std_ulogic := '0';
  signal m2s   : axi_m2s_t := AXI_M2S_IDLE;
  signal s2m   : axi_s2m_t;
  signal irqs  : std_ulogic_vector(3 downto 0) := (others => '0');
  signal irq   : std_ulogic;

  function to_unsigned(value, width : natural) return ieee.numeric_std.unsigned is
  begin
    return ieee.numeric_std.to_unsigned(value, width);
  end function;

  procedure write_reg(
    signal m : inout axi_m2s_t;
    signal s : in axi_s2m_t;
    signal c : in std_ulogic;
    addr : natural;
    data : data_t;
    strb : strb_t := (others => '1')) is
  begin
    m.aw <= (addr => std_ulogic_vector(to_unsigned(addr, ADDR_WIDTH)), prot => "000", valid => '1');
    m.w  <= (data => data, strb => strb, valid => '1');
    m.bready <= '1';
    wait until rising_edge(c) and s.b.valid = '1';
    m.aw.valid <= '0';
    m.w.valid  <= '0';
    wait until rising_edge(c);
    m.bready <= '0';
  end procedure;

  procedure read_reg(
    signal m : inout axi_m2s_t;
    signal s : in axi_s2m_t;
    signal c : in std_ulogic;
    addr : natural;
    data : out data_t) is
  begin
    m.ar <= (addr => std_ulogic_vector(to_unsigned(addr, ADDR_WIDTH)), prot => "000", valid => '1');
    m.rready <= '1';
    wait until rising_edge(c) and s.r.valid = '1';
    data := s.r.data;
    m.ar.valid <= '0';
    wait until rising_edge(c);
    m.rready <= '0';
  end procedure;

begin
  clk   <= not clk after 4 ns;
  rst_n <= '1' after 20 ns;

  dut : entity work.axi_lite_regs
    generic map (VERSION => 16#0203#, NUM_IRQS => irqs'length)
    port map (clk, rst_n, m2s, s2m, irqs, irq, control => open, scratch => open);

  stimulus : process is
    variable value : data_t;
  begin
    wait until rst_n = '1';
    read_reg(m2s, s2m, clk, 16#000#, value);
    assert value(15 downto 0) = x"0203" report "bad version" severity error;
    write_reg(m2s, s2m, clk, 16#100#, x"1234_5678", strb => "0011");
    write_reg(m2s, s2m, clk, 16#004#, x"0000_00A5");
    read_reg(m2s, s2m, clk, 16#004#, value);
    assert value = x"0000_00A5" report "control readback" severity error;
    irqs <= "0100";
    wait until rising_edge(clk);
    irqs <= "0000";
    wait until irq = '1';
    write_reg(m2s, s2m, clk, 16#00C#, (2 => '1', others => '0'));
    wait;
  end process stimulus;
end architecture sim;
