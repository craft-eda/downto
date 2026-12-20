-- Checks the scheduler cycle by cycle against a loop-based model, the grant
-- shares under full load and a starvation bound under random load.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

library sched_lib;
use sched_lib.sched_pkg.all;

entity wrr_tb is
  generic (
    QUEUES : positive := 4;
    ROUNDS : positive := 5;
    RANDOM : natural  := 400);
end entity wrr_tb;

architecture sim of wrr_tb is
  constant PERIOD  : time           := 10 ns;
  constant WEIGHTS : weight_array_t := falling_weights(QUEUES);
  constant TOTAL   : positive       := sum(WEIGHTS);

  type count_array_t is array (0 to QUEUES - 1) of natural;

  -- Loop-based reference with the same policy as the design.
  type model_t is record
    credits : count_array_t;
    current : natural;
    refills : natural;
  end record model_t;

  signal clk         : std_ulogic := '0';
  signal rst         : std_ulogic := '1';
  signal req         : std_ulogic_vector(0 to QUEUES - 1) := (others => '0');
  signal grant       : std_ulogic_vector(0 to QUEUES - 1);
  signal grant_idx   : natural range 0 to QUEUES - 1;
  signal grant_valid : std_ulogic;
  signal refills     : natural;
  signal done        : boolean := false;

  function full_credits return count_array_t is
    variable c : count_array_t;
  begin
    for q in c'range loop
      c(q) := WEIGHTS(q);
    end loop;
    return c;
  end function full_credits;

  procedure model_step (
    variable m     : inout model_t;
    constant r     : in    std_ulogic_vector;
    variable pick  : out   integer) is
    variable found : boolean := false;
    variable any   : boolean := false;
    variable q     : natural;
  begin
    pick := -1;
    for k in 0 to QUEUES - 1 loop
      if r(k) = '1' then
        any := true;
        if m.credits(k) > 0 then
          found := true;
        end if;
      end if;
    end loop;
    if any and not found then
      m.credits := full_credits;
      m.refills := m.refills + 1;
    end if;
    for k in 0 to QUEUES - 1 loop
      q := (m.current + k) mod QUEUES;
      if r(q) = '1' and m.credits(q) > 0 then
        pick         := q;
        m.credits(q) := m.credits(q) - 1;
        m.current    := q;
        exit;
      end if;
    end loop;
  end procedure model_step;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity sched_lib.wrr_scheduler
    generic map (QUEUES => QUEUES, WEIGHTS => WEIGHTS)
    port map (
      clk => clk, rst => rst, req => req, grant => grant, grant_idx => grant_idx,
      grant_valid => grant_valid, refills => refills);

  stimulus : process is
    variable m       : model_t := (credits => full_credits, current => 0, refills => 0);
    variable pick    : integer;
    variable counts  : count_array_t := (others => 0);
    variable waiting : count_array_t := (others => 0);
    variable worst   : natural := 0;
    variable s1, s2  : positive := 99;
    variable x       : real;
    variable r       : std_ulogic_vector(0 to QUEUES - 1);

    -- Apply a request vector for one clock and compare with the model.
    procedure step (constant vec : in std_ulogic_vector) is
    begin
      req <= vec;
      wait until rising_edge(clk);
      model_step(m, vec, pick);
      wait until falling_edge(clk);
      if pick < 0 then
        assert grant_valid = '0' report "unexpected grant" severity failure;
      else
        assert grant_valid = '1' and grant_idx = pick and grant = one_hot(pick, QUEUES)
          report "granted " & natural'image(grant_idx) & ", model picks "
                 & integer'image(pick)
          severity failure;
        counts(pick) := counts(pick) + 1;
      end if;
      assert refills = m.refills
        report "refills " & natural'image(refills) & ", model " & natural'image(m.refills)
        severity failure;
      for q in 0 to QUEUES - 1 loop
        if vec(q) = '1' and pick /= q then
          waiting(q) := waiting(q) + 1;
          if waiting(q) > worst then
            worst := waiting(q);
          end if;
        else
          waiting(q) := 0;
        end if;
      end loop;
    end procedure step;
  begin
    wait until falling_edge(clk);
    wait until falling_edge(clk);
    rst <= '0';

    -- Full load: every round grants each queue exactly its weight.
    for round in 1 to ROUNDS loop
      for c in 1 to TOTAL loop
        step((0 to QUEUES - 1 => '1'));
      end loop;
    end loop;
    for q in 0 to QUEUES - 1 loop
      assert counts(q) = ROUNDS * WEIGHTS(q)
        report "queue " & natural'image(q) & " got " & natural'image(counts(q))
               & " grants, weight " & natural'image(WEIGHTS(q))
        severity failure;
    end loop;

    -- Idle cycles grant nothing.
    step((0 to QUEUES - 1 => '0'));
    step((0 to QUEUES - 1 => '0'));

    -- Random load.
    for n in 1 to RANDOM loop
      for q in r'range loop
        uniform(s1, s2, x);
        r(q) := '1' when x < 0.6 else '0';
      end loop;
      step(r);
    end loop;
    -- A requesting queue waits at most for the others to spend two rounds of credit.
    assert worst <= 2 * TOTAL
      report "starvation: waited " & natural'image(worst) & " cycles" severity failure;
    report "worst wait " & natural'image(worst) & " cycles, "
           & natural'image(m.refills) & " refills";
    report "wrr_scheduler: PASS";
    done <= true;
    std.env.finish;
  end process stimulus;
end architecture sim;
