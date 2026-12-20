library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.guard_pkg.all;

entity shared_bus_tb is
  generic (MASTERS : positive := 3);
end entity shared_bus_tb;

architecture sim of shared_bus_tb is
  function payloads(n : positive) return byte_vector is
    variable v : byte_vector(0 to n - 1);
  begin
    for i in v'range loop
      v(i) := to_unsigned(16#11# * (i + 1), byte'length);
    end loop;
    return v;
  end function;

  constant DATA : byte_vector(0 to MASTERS - 1) := payloads(MASTERS);

  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal request    : std_ulogic_vector(0 to MASTERS - 1) := (others => '0');
  signal grant_id   : natural range 0 to MASTERS - 1;
  signal bus_value  : byte;
  signal held_value : byte;
  signal irq        : std_logic;
begin
  clk <= not clk after 5 ns;

  dut : entity work.shared_bus
    generic map (MASTERS => MASTERS)
    port map (
      clk        => clk,
      rst        => rst,
      request    => request,
      payload    => DATA,
      grant_id   => grant_id,
      bus_value  => bus_value,
      held_value => held_value,
      irq        => irq
    );

  stimulus : process is
  begin
    wait until falling_edge(clk);
    rst <= '0';
    for i in 0 to MASTERS - 1 loop
      request    <= (others => '0');
      request(i) <= '1';
      wait until falling_edge(clk);
      wait until falling_edge(clk);
      assert grant_id = i report "grant did not move to " & integer'image(i) severity error;
      assert bus_value = rotate_left(DATA(i), MASTERS mod 8)
        report "bus carries " & to_hstring(bus_value) severity error;
    end loop;
    request <= (others => '0');
    wait for 30 ns;
    assert bus_value = IDLE report "bus not released" severity error;
    assert held_value = (DATA(MASTERS - 1) xor to_unsigned(MASTERS - 1, 8))
      report "register signal lost its value" severity error;
    finish;
  end process stimulus;
end architecture sim;
