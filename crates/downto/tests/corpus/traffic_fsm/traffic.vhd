library ieee;
use ieee.std_logic_1164.all;
use work.traffic_pkg.all;

entity traffic_controller is
  generic (
    TICK  : time := 100 ms;
    TIMES : phase_times := DEFAULT_TIMES
  );
  port (
    clk        : in  std_ulogic;
    rst        : in  std_ulogic;
    walk_req   : in  std_ulogic;
    ns_lamp    : out lamp := RED_LAMP;
    ew_lamp    : out lamp := RED_LAMP;
    phase_code : out bit_vector(2 downto 0);
    current    : out phase
  );
end entity traffic_controller;

architecture two_process of traffic_controller is
  constant COUNTS : phase_counts := to_counts(TIMES, TICK);
  constant SHORT  : natural := COUNTS(NS_YELLOW);

  signal state, next_state : phase := NS_GREEN;
  signal timer, next_timer : natural range 0 to longest(COUNTS) := 0;
  signal walk_pending      : boolean := false;

  attribute encoding of state : signal is "onehot";
begin
  assert phase'pos(phase'high) = 5 and phase'val(3) = EW_GREEN severity failure;
  assert phase'rightof(NS_GREEN) = NS_YELLOW and phase'leftof(EW_CLEAR) = EW_YELLOW severity failure;
  assert following(phase'high) = phase'low and preceding(phase'low) = phase'high severity failure;

  registers : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state        <= NS_GREEN;
        timer        <= COUNTS(NS_GREEN) - 1;
        walk_pending <= false;
      else
        state <= next_state;
        timer <= next_timer;
        if walk_req = '1' then
          walk_pending <= true;
        elsif state /= next_state and not is_green(next_state) then
          walk_pending <= false;
        end if;
      end if;
    end if;
  end process registers;

  transitions : process (all) is
  begin
    next_state <= state;
    next_timer <= timer;
    if timer = 0 then
      next_state <= following(state);
      next_timer <= COUNTS(following(state)) - 1;
    elsif is_green(state) and walk_pending and timer > SHORT then
      next_timer <= SHORT;
    else
      next_timer <= timer - 1;
    end if;
  end process transitions;

  ns_lamp <= lamp_of(state, true);
  ew_lamp <= lamp_of(state, false);

  with state select phase_code <=
    NS_GREEN'lamp_code when NS_GREEN,
    NS_YELLOW'lamp_code when NS_YELLOW,
    EW_GREEN'lamp_code when EW_GREEN,
    EW_YELLOW'lamp_code when EW_YELLOW,
    "100" when others;

  current <= state;
end architecture two_process;

library ieee;
use ieee.std_logic_1164.all;
use std.env.finish;
use work.traffic_pkg.all;

entity traffic_tb is
  generic (TICK_MS : positive := 250);
end entity traffic_tb;

architecture sim of traffic_tb is
  constant TICK  : time := TICK_MS * 1 ms;
  constant TIMES : phase_times := (
    NS_GREEN => 4 sec, EW_GREEN => 3 sec,
    NS_YELLOW | EW_YELLOW => 1 sec,
    NS_CLEAR | EW_CLEAR => 500 ms);

  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal walk_req   : std_ulogic := '0';
  signal ns_lamp    : lamp := RED_LAMP;
  signal ew_lamp    : lamp := RED_LAMP;
  signal phase_code : bit_vector(2 downto 0);
  signal current    : phase;
begin
  clk <= not clk after TICK / 2;

  dut : entity work.traffic_controller(two_process)
    generic map (TICK => TICK, TIMES => TIMES)
    port map (clk, rst, walk_req, ns_lamp, ew_lamp, phase_code, current);

  safety : process (ns_lamp, ew_lamp) is
  begin
    assert ns_lamp.red = '1' or ew_lamp.red = '1' report "conflicting greens" severity failure;
  end process safety;

  order : process is
    variable seen : phase := NS_GREEN;
  begin
    wait for 2 * TICK;
    rst <= '0';
    for step in 1 to 2 * (phase'pos(phase'high) + 1) loop
      wait on current;
      assert current = following(seen)
        report "jumped from " & phase'image(seen) & " to " & phase'image(current) severity error;
      seen := current;
    end loop;
    walk_req <= '1', '0' after TICK;
    wait until current = NS_GREEN for 60 sec;
    finish;
  end process order;
end architecture sim;
