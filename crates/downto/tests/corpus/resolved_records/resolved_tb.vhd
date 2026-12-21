-- Runs the shared bus for a number of rounds and checks every resolved
-- value against a model of which agents drive in each slot. With a rogue
-- agent configured, the request record must resolve to COLLISION in the
-- rogue slot and the summed error count must track the collisions.
use work.res_pkg.all;

entity resolved_tb is
  generic (
    AGENTS     : positive := 5;
    LANES      : positive := 4;
    ROUNDS     : positive := 6;
    ROGUE_ID   : natural  := natural'high;
    ROGUE_SLOT : natural  := natural'high
  );
end entity resolved_tb;

architecture sim of resolved_tb is
  signal clk        : bit := '0';
  signal bus_req    : request_t;
  signal bus_ready  : bit;
  signal bus_lanes  : wire_vector(0 to LANES - 1);
  signal bus_status : status_t;
  signal slot       : natural;
  signal running    : boolean := true;

  type count_array is array (0 to AGENTS - 1) of natural;
begin
  clk <= not clk after 5 ns when running;

  dut : entity work.shared_bus
    generic map (AGENTS => AGENTS, LANES => LANES, ROGUE_ID => ROGUE_ID,
                 ROGUE_SLOT => ROGUE_SLOT)
    port map (clk => clk, bus_req => bus_req, bus_ready => bus_ready,
              bus_lanes => bus_lanes, bus_status => bus_status, slot_out => slot);

  check : process is
    variable sent        : count_array := (others => 0);
    variable drivers     : natural;
    variable owner       : natural;
    variable want_lanes  : wire_vector(0 to LANES - 1);
    variable want        : request_t;
    variable collisions  : natural := 0;
    variable cycle_slot  : natural;

    procedure add_driver (id : natural) is
    begin
      drivers := drivers + 1;
      owner   := id;
      want_lanes(id mod LANES) := HIGH;
    end procedure add_driver;
  begin
    for cycle in 0 to ROUNDS * (AGENTS + 1) - 1 loop
      -- The agents act on the slot value before this rising edge.
      wait until clk = '1';
      cycle_slot := slot'last_value when slot'event else slot;
      wait until clk = '0';
      drivers    := 0;
      want_lanes := (others => FLOAT);
      if cycle_slot < AGENTS then
        add_driver(cycle_slot);
      end if;
      if cycle_slot = ROGUE_SLOT and ROGUE_ID < AGENTS and ROGUE_ID /= cycle_slot then
        add_driver(ROGUE_ID);
      end if;

      case drivers is
        when 0 =>
          want := NO_REQUEST;
        when 1 =>
          want := (valid => true, owner => owner, addr => (owner * 16 + sent(owner)) mod 256,
                   data => owner * 1000 + sent(owner));
        when others =>
          want       := COLLISION;
          collisions := collisions + 1;
      end case;

      assert bus_req = want
        report "slot " & integer'image(cycle_slot) & ": request owner "
          & integer'image(bus_req.owner) & " data " & integer'image(bus_req.data)
          & ", expected owner " & integer'image(want.owner)
        severity failure;
      assert (bus_ready = '0') = (drivers > 0)
        report "ready wire wrong in slot " & integer'image(cycle_slot) severity failure;
      for l in want_lanes'range loop
        assert bus_lanes(l) = want_lanes(l)
          report "lane " & integer'image(l) & " is " & wire_t'image(bus_lanes(l))
            & ", expected " & wire_t'image(want_lanes(l))
          severity failure;
      end loop;
      assert bus_status.busy = (drivers > 0) report "busy flag" severity failure;

      -- Each driving agent advanced its own counter.
      if cycle_slot < AGENTS then
        sent(cycle_slot) := sent(cycle_slot) + 1;
      end if;
      if drivers > 1 then
        sent(ROGUE_ID) := sent(ROGUE_ID) + 1;
      end if;
    end loop;

    -- Every agent counts every collision it saw.
    wait until clk = '1';
    wait until clk = '0';
    wait until clk = '1';
    assert bus_status.errors = AGENTS * collisions
      report "error total " & integer'image(bus_status.errors) & ", expected "
        & integer'image(AGENTS * collisions)
      severity failure;
    if ROGUE_ID < AGENTS and ROGUE_SLOT < AGENTS and ROGUE_ID /= ROGUE_SLOT then
      assert collisions = ROUNDS or collisions = ROUNDS - 1
        report "expected one collision per round, saw " & integer'image(collisions)
        severity failure;
    else
      assert collisions = 0 severity failure;
    end if;
    report "collisions " & integer'image(collisions);
    report "resolved_records: PASS";
    running <= false;
    wait for 10 ns;
    std.env.finish;
  end process check;
end architecture sim;
