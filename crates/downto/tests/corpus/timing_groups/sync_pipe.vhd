library ieee;
use ieee.std_logic_1164.all;
use work.timing_pkg.all;

entity sync_pipe is
  generic (
    WIDTH   : positive       := 8;
    STAGES  : positive       := 3;
    T_SETUP : time           := 200 ps;
    T_HOLD  : time           := 100 ps;
    LOAD    : capacitance    := 50_000 aF;
    DRIVE   : drive_strength := 2.0e3;
    PVT     : corner         := TYPICAL
  );
  port (
    clk : in  std_ulogic;
    d   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    q   : out std_ulogic_vector(WIDTH - 1 downto 0)
  );

  constant PATH_BUDGET : time := 5 ns;
  group d_to_q : pin_pair (d, q);
  group io : port_bundle (clk, d, q);
begin
  -- Passive checks executed for every instance.
  setup_check : process (clk) is
  begin
    if rising_edge(clk) then
      assert d'stable(T_SETUP)
        report "setup violation at " & d'path_name severity warning;
    end if;
  end process setup_check;

  hold_check : postponed assert not (d'event and clk = '1' and clk'last_event < T_HOLD)
    report "hold violation at " & d'instance_name severity warning;

  budget_check : assert T_SETUP + T_HOLD < PATH_BUDGET
    report "setup and hold exceed the path budget" severity failure;
end entity sync_pipe;

architecture rtl of sync_pipe is
  constant T_WIRE : time := rc_delay(DRIVE, LOAD, PVT);
  type stage_array is array (0 to STAGES) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal pipe      : stage_array;
  signal settled   : boolean;
  signal activity  : natural := 0;
  signal last_seen : std_ulogic_vector(WIDTH - 1 downto 0);

  group pipe_bank : reg_bank (pipe, last_seen);
  group feedthrough : pin_pair (settled, activity);
begin
  assert T_WIRE < PATH_BUDGET / STAGES
    report "wire delay " & time'image(T_WIRE) & " too slow" severity failure;

  pipe(0) <= transport d after T_WIRE;

  shift : for i in 1 to STAGES generate
    pipe(i) <= pipe(i - 1) when rising_edge(clk);
  end generate shift;

  -- Pulses shorter than half the wire delay are filtered on the output buffer.
  q <= reject T_WIRE / 2 inertial pipe(STAGES) after T_WIRE;

  settled   <= d'quiet(T_SETUP);
  last_seen <= d'delayed(T_HOLD);

  count : process is
  begin
    wait on d'transaction;
    activity <= activity + 1;
  end process count;
end architecture rtl;
