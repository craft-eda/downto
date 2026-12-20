library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.bus_pkg.all;

entity shared_bus_tb is
  generic (MASTERS : positive := 4; WIDTH : positive := 16);
end entity shared_bus_tb;

architecture sim of shared_bus_tb is
  function addresses_for(n, w : positive) return word_array is
    variable a : word_array(0 to n - 1)(w - 1 downto 0);
  begin
    for i in a'range loop
      a(i) := std_ulogic_vector(to_unsigned(16#100# * (i + 1) + i, w));
    end loop;
    return a;
  end function;

  constant ADDRS : word_array := addresses_for(MASTERS, WIDTH);

  signal clk      : std_ulogic := '0';
  signal requests : std_ulogic_vector(MASTERS - 1 downto 0) := (others => '0');
  signal raise    : std_ulogic_vector(MASTERS - 1 downto 0) := (others => 'Z');
  signal bus_addr : std_logic_vector(WIDTH - 1 downto 0);
  signal owner    : integer;
  signal ack      : std_logic;
  signal irq      : std_ulogic_vector(MASTERS - 1 downto 0);
  signal running  : boolean := true;
begin
  clk <= not clk after 5 ns when running;

  dut : entity work.shared_bus
    generic map (MASTERS => MASTERS, WIDTH => WIDTH)
    port map (clk => clk, requests => requests, addresses => ADDRS, raise => raise,
              bus_addr => bus_addr, owner => owner, ack => ack, irq => irq);

  mon : entity work.bus_monitor(counting)
    generic map (WIDTH => WIDTH)
    port map (clk => clk, bus_addr => bus_addr, ack => ack);

  stimulus : process is
    alias grant is << signal .shared_bus_tb.dut.grant : grant_t >>;
  begin
    wait until rising_edge(clk);
    for m in 0 to MASTERS - 1 loop
      requests <= (others => '0');
      requests(m) <= '1';
      raise(m) <= '1';
      wait until rising_edge(clk);
      wait until rising_edge(clk);
      wait for 4 ns;
      assert grant = m report "grant " & integer'image(grant) severity error;
      assert owner = m report "owner " & integer'image(owner) severity error;
      assert bus_addr = ADDRS(m) report "address mismatch" severity error;
      assert ack = '1' report "no acknowledge" severity error;
      assert irq(m) = '1' report "interrupt flag lost" severity error;
      raise(m) <= '0';
    end loop;
    requests <= (others => '0');
    wait until rising_edge(clk);
    wait until rising_edge(clk);
    wait for 4 ns;
    assert grant = -1 severity error;
    assert owner = MASTERS - 1 report "register kind must hold the last owner" severity error;
    assert bus_addr = (bus_addr'range => 'Z') severity error;
    running <= false;
    wait for 300 ns;
    finish;
  end process stimulus;
end architecture sim;
