library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
library soc_lib;
use soc_lib.periph_pkg.all;

entity soc_tb is
end entity soc_tb;

architecture sim of soc_tb is
  signal clk   : std_ulogic := '0';
  signal rst   : std_ulogic := '1';
  signal addr  : std_ulogic_vector(9 downto 0) := (others => '0');
  signal we    : std_ulogic := '0';
  signal wdata : word_t := (others => '0');
  signal rdata : word_t;
  signal leds  : std_ulogic_vector(15 downto 0);
  signal irq   : std_ulogic;
begin
  clk <= not clk after 5 ns;

  dut : configuration work.soc_cfg
    port map (clk, rst, addr, we, wdata, rdata, leds, irq);

  stimulus : process is
    procedure write(bank, slot : natural; value : natural) is
    begin
      addr  <= std_ulogic_vector(to_unsigned(bank, 2)) & std_ulogic_vector(to_unsigned(slot * 64, 8));
      wdata <= std_ulogic_vector(to_unsigned(value, 32));
      we    <= '1';
      wait until rising_edge(clk);
      we    <= '0';
    end procedure;
  begin
    wait until rising_edge(clk);
    rst <= '0';
    write(0, 0, 16#A5#);
    write(0, 1, 3);
    wait until rising_edge(clk);
    assert leds(7 downto 0) = x"A5" report "main gpio" severity error;
    wait until irq = '1' for 200 ns;
    assert irq = '1' report "main timer never expired" severity error;
    finish;
  end process stimulus;
end architecture sim;
