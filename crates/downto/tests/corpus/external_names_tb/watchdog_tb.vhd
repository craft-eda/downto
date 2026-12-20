library ieee;
use ieee.std_logic_1164.all;
use std.env.finish;
use work.wd_pkg.all;

entity watchdog_tb is
  generic (
    TIMEOUT : positive := 12;
    DIVIDE  : positive := 3
  );
end entity watchdog_tb;

architecture sim of watchdog_tb is
  constant PERIOD : time := 10 ns;
  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal arm     : std_ulogic := '0';
  signal kick    : std_ulogic := '0';
  signal warning : std_ulogic;
  signal expired : std_ulogic;
  signal done    : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity work.watchdog
    generic map (TIMEOUT => TIMEOUT, DIVIDE => DIVIDE)
    port map (clk => clk, rst => rst, arm => arm, kick => kick, warning => warning, expired => expired);

  observer : block is
    alias state is << signal ^.dut.state : wd_state >>;
    signal last : wd_state := DISARMED;
  begin
    track : process (state) is
    begin
      assert state /= DISARMED or last = DISARMED or rst = '1'
        report "watchdog disarmed itself" severity error;
      last <= state;
    end process track;
  end block observer;

  stimulus : process is
    alias count is << signal .watchdog_tb.dut.count : natural >>;
    alias tick is << signal .watchdog_tb.dut.pre.tick : std_ulogic >>;
    alias limit is << constant .watchdog_tb.dut.LIMIT : natural >>;
    alias warn is << constant dut.WARN : natural >>;

    procedure cycles(n : natural) is
    begin
      for i in 1 to n loop
        wait until rising_edge(clk);
      end loop;
    end procedure;
  begin
    assert limit = TIMEOUT report "LIMIT is " & integer'image(limit) severity failure;
    assert warn = warn_point(TIMEOUT) severity failure;

    cycles(2);
    rst <= '0';
    arm <= '1';
    cycles(1);
    arm <= '0';

    for round in 1 to 3 loop
      cycles(DIVIDE * (warn - 1));
      assert warning = '0' and count < warn report "early warning" severity error;
      kick <= '1';
      cycles(1);
      kick <= '0';
      cycles(1);
      assert count = 0 report "kick did not clear the counter" severity error;
    end loop;

    count <= force limit - 1;
    tick  <= force '1';
    cycles(1);
    count <= release;
    tick  <= release;
    cycles(1);
    assert expired = '1' report "forced count did not expire" severity error;

    << signal .watchdog_tb.dut.kick : std_ulogic >> <= force '1';
    cycles(2);
    assert expired = '1' report "expired state must ignore kicks" severity error;
    << signal .watchdog_tb.dut.kick : std_ulogic >> <= release;

    done <= true;
    finish;
  end process stimulus;
end architecture sim;
