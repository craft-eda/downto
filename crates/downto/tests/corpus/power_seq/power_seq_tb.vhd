library ieee;
use ieee.std_logic_1164.all;
use std.env.finish;
use work.pwr_pkg.all;

entity power_seq_tb is
  generic (RAILS : positive := 4);
end entity power_seq_tb;

architecture sim of power_seq_tb is
  constant PERIOD : time := 10 ns;
  constant RAMP_TIMES : time_vector(0 to 3) := (1 us, 500 ns, 2 us, 300 ns);

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal request  : std_ulogic := '0';
  signal pgood    : std_ulogic_vector(RAILS - 1 downto 0);
  signal enable   : std_ulogic_vector(RAILS - 1 downto 0);
  signal all_good : std_ulogic;
  signal fault    : std_ulogic;
  signal done     : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity work.power_seq
    generic map (RAILS => RAILS, CLK_PERIOD => PERIOD, RAMP_TIMES => RAMP_TIMES)
    port map (
      clk => clk, rst => rst, request => request, pgood => pgood,
      enable => enable, all_good => all_good, fault => fault
    );

  -- Each regulator reports power-good a little before its nominal ramp time.
  regulators : for i in 0 to RAILS - 1 generate
    pgood(i) <= transport enable(i) after RAMP_TIMES(i) * 4 / 5;
  end generate regulators;

  stimulus : process is
    alias log is << variable .power_seq_tb.dut.log : event_log_t >>;
    alias dut_pgood is << signal .power_seq_tb.dut.pgood : std_ulogic_vector(RAILS - 1 downto 0) >>;
    alias dut_enable is << signal .power_seq_tb.dut.enable : std_ulogic_vector(RAILS - 1 downto 0) >>;
    alias board_brownout is << signal @work.pwr_pkg.brownout : std_ulogic >>;

    variable inhibit : boolean := true;
    variable events  : natural;

    procedure expect(variable from : inout event_log_t; kind : event_kind_t; n : natural) is
    begin
      read_count(from, kind, events);
      assert events = n
        report event_kind_t'image(kind) & " logged " & integer'image(events) & " times"
        severity error;
    end procedure;

    procedure power_cycle_off is
    begin
      request <= '0';
      wait until rising_edge(clk) and fault = '0' and all_good = '0';
      wait for 3 us;
    end procedure;
  begin
    wait for 5 * PERIOD;
    rst <= '0';

    request <= '1';
    wait until all_good = '1' for 20 us;
    assert all_good = '1' report "rails did not come up" severity error;
    expect(log, POWER_UP, 1);

    dut_pgood <= force in (dut_pgood'range => '0');
    wait until fault = '1' for 1 us;
    assert fault = '1' report "forced pgood loss not detected" severity error;
    dut_pgood <= release in;
    expect(log, RAIL_FAULT, 1);
    power_cycle_off;

    dut_enable <= force out (dut_enable'range => '0') when inhibit else (dut_enable'range => '1');
    request <= '1';
    wait until fault = '1' for 20 us;
    assert fault = '1' report "inhibited rail did not time out" severity error;
    assert enable = (enable'range => '0') report "rails enabled after timeout" severity error;
    dut_enable <= release out;
    expect(log, RAIL_FAULT, 2);
    power_cycle_off;

    request <= '1';
    wait until all_good = '1' for 20 us;
    board_brownout <= force '1';
    wait until fault = '1' for 1 us;
    board_brownout <= release;
    assert fault = '1' report "brownout not detected" severity error;
    power_cycle_off;
    expect(log, BROWNOUT_TRIP, 1);
    expect(log, POWER_UP, 2);

    done <= true;
    finish;
  end process stimulus;
end architecture sim;
