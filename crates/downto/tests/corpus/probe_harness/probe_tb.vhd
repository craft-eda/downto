context work.throttle_ctx;
use work.throttle_pkg.all;

entity probe_tb is
  generic (DWELL : positive := 4);
end entity probe_tb;

architecture sim of probe_tb is
  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal temp     : unsigned(9 downto 0) := 10d"500";
  signal override : std_ulogic_vector(1 downto 0) := "00";
  signal duty_s   : unsigned(7 downto 0);
  signal pwm      : std_ulogic;
  signal running  : boolean := true;
begin
  clk <= not clk after 5 ns when running;

  dut : entity work.throttle
    generic map (DWELL => DWELL)
    port map (clk, rst, temp, override, duty_s, pwm);

  check : process is
    alias level is << signal .probe_tb.dut.level : level_t >>;
    alias dwell_c is << signal .probe_tb.dut.dwell_c : natural >>;
    alias pwm_port is << signal .probe_tb.dut.pwm : std_ulogic >>;
    alias enable is << signal @work.throttle_pkg.global_enable : std_ulogic >>;
    constant HOT : unsigned(9 downto 0) := << constant .probe_tb.dut.HOT_CODE : unsigned(9 downto 0) >>;
    variable ones : natural;
  begin
    wait until rising_edge(clk);
    rst <= '0';
    temp <= HOT + 10;
    for i in 1 to 2 * (DWELL + 1) loop
      wait until rising_edge(clk);
    end loop;
    assert level = HALF report "expected two throttle steps, at " & level_t'image(level) severity failure;

    level <= force QUARTER;
    wait until rising_edge(clk);
    wait for 1 ns;
    assert duty_s = DUTY(QUARTER) report "forced level not visible" severity failure;
    level <= release;

    dwell_c <= force 0;
    pwm_port <= force '1';
    wait for 1 ns;
    assert pwm = '1' report "forced port value not propagated" severity failure;
    pwm_port <= release;
    dwell_c <= release;

    override <= "10";
    wait for 1 ns;
    assert duty_s = DUTY(HALTED) severity failure;

    enable <= force '0';
    ones := 0;
    for i in 1 to 256 loop
      wait until rising_edge(clk);
      if pwm = '1' then
        ones := ones + 1;
      end if;
    end loop;
    assert ones = 0 report "PWM active while globally disabled" severity failure;
    enable <= release;
    running <= false;
    report "probe_harness: PASS";
    wait for 10 ns;
    std.env.finish;
  end process check;
end architecture sim;
