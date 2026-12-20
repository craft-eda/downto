library ieee;
use ieee.std_logic_1164.all;
use work.wired_pkg.all;

entity irq_tb is
  generic (SOURCES : positive := 6);
end entity irq_tb;

architecture sim of irq_tb is
  signal clk     : std_ulogic := '0';
  signal fire    : std_ulogic_vector(0 to SOURCES - 1) := (others => '0');
  signal ack     : std_ulogic_vector(0 to SOURCES - 1) := (others => '0');
  signal claim   : std_ulogic_vector(0 to SOURCES - 1) := (others => '0');
  signal vector  : natural range 0 to 4;
  signal owner   : integer;
  signal busy    : bit;
  signal pending : std_ulogic_vector(3 downto 0);
begin
  clk <= not clk after 5 ns;

  dut : entity work.wired_irq_ctrl
    generic map (SOURCES => SOURCES)
    port map (clk, fire, ack, claim, vector, owner, busy, pending);

  stimulus : process is
  begin
    wait until rising_edge(clk);
    assert busy = '1' report "idle bus must float high" severity error;
    fire(2) <= '1';
    wait until rising_edge(clk);
    fire(2) <= '0';
    wait for 20 ns;
    assert vector = 3 report "line 2 maps to vector 3, got " & integer'image(vector) severity error;
    assert pending = "0100" severity error;

    claim(1) <= '1';
    claim(SOURCES - 1) <= '1';
    wait for 5 ns;
    assert busy = '0' report "claim must pull the bus low" severity error;
    assert owner = SOURCES - 1 report "highest claimant owns the bus" severity error;
    claim <= (others => '0');
    wait for 5 ns;
    assert busy = '1' report "released bus floats high" severity error;
    assert owner = SOURCES - 1 report "register kind keeps the last owner" severity error;

    ack(2) <= '1';
    wait until rising_edge(clk);
    ack(2) <= '0';
    wait for 20 ns;
    assert vector = 0 report "acknowledged interrupt still pending" severity error;
    std.env.finish;
  end process stimulus;
end architecture sim;
