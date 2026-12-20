library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity arbiter_tb is
  generic (N : positive := 6);
end entity arbiter_tb;

architecture sim of arbiter_tb is
  signal clk  : std_ulogic := '0';
  signal rst  : std_ulogic := '1';
  signal done : std_ulogic := '0';
  signal req  : std_ulogic_vector(N - 1 downto 0) := (others => '0');

  type grants_t is array (boolean) of std_ulogic_vector(N - 1 downto 0);
  signal grants : grants_t;
  signal ref_grant : std_ulogic_vector(3 downto 0);
  signal ref_any   : std_ulogic;
begin
  clk <= not clk after 5 ns;
  rst <= '0' after 12 ns;

  policies : for policy in boolean generate
    dut : entity work.arbiter
      generic map (N => N, ROUND_ROBIN => policy)
      port map (clk => clk, rst => rst, req => req, done => done,
                grant => grants(policy), owner => open);
  end generate policies;

  reference : entity work.prio4
    port map (req => req(3 downto 0), grant => ref_grant, index => open, any => ref_any);

  stimulus : process is
    variable pattern : unsigned(N - 1 downto 0) := to_unsigned(1, N);
  begin
    wait until rst = '0';
    for step in 0 to 4 * N loop
      req <= std_ulogic_vector(pattern);
      pattern := pattern rol 1 when step mod 3 = 0 else pattern + 3;
      wait until rising_edge(clk);
      done <= '1';
      wait until rising_edge(clk);
      done <= '0';
      wait until falling_edge(clk);
      assert (grants(false)(3 downto 0) ?= ref_grant) or (or req(N - 1 downto 4))
        report "fixed-priority grant differs from reference" severity error;
      assert (grants(true) and not req) = (N - 1 downto 0 => '0')
        report "grant without request" severity error;
    end loop;
    wait;
  end process stimulus;
end architecture sim;
