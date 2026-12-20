library ieee;
use ieee.std_logic_1164.all;
use std.env.finish;
use work.job_pkg.all;

entity job_sched_tb is
  generic (WORKERS : positive := 2; JOBS : positive := 12);
end entity job_sched_tb;

architecture sim of job_sched_tb is
  package local_queue is new work.prio_queue_pkg
    generic map (item_t => job_t, before => urgent_first, CAPACITY => JOBS, EMPTY => NO_JOB);
  use local_queue.all;

  function job_for(n : natural) return job_t is
  begin
    return (priority => (n * 5) mod 8, id => n, arrival => n);
  end function;

  function expected_order return integer_vector is
    variable q   : queue_t := EMPTY_QUEUE;
    variable j   : job_t;
    variable ids : integer_vector(0 to JOBS - 1);
  begin
    for n in 0 to JOBS - 1 loop
      push(q, job_for(n));
    end loop;
    for n in ids'range loop
      pop(q, j);
      ids(n) := j.id;
    end loop;
    return ids;
  end function;

  constant ORDER : integer_vector := expected_order;

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal submit   : std_ulogic := '0';
  signal job_in   : job_t := NO_JOB;
  signal idle     : std_ulogic_vector(WORKERS - 1 downto 0) := (others => '0');
  signal dispatch : std_ulogic_vector(WORKERS - 1 downto 0);
  signal job_out  : job_t;
  signal backlog  : natural;
  signal full     : std_ulogic;
begin
  clk <= not clk after 5 ns;

  dut : entity work.job_sched
    generic map (WORKERS => WORKERS)
    port map (clk => clk, rst => rst, submit => submit, job_in => job_in, idle => idle,
              dispatch => dispatch, job_out => job_out, backlog => backlog, full => full);

  stimulus : process is
  begin
    wait until rising_edge(clk);
    rst <= '0';
    for n in 0 to JOBS - 1 loop
      submit <= '1';
      job_in <= job_for(n);
      wait until rising_edge(clk);
    end loop;
    submit <= '0';
    wait until rising_edge(clk);
    assert backlog = JOBS report "backlog " & integer'image(backlog) severity error;
    idle <= (0 => '1', others => '0');
    for n in ORDER'range loop
      loop
        wait until rising_edge(clk);
        wait for 1 ns;
        exit when dispatch(0) = '1';
      end loop;
      assert job_out.id = ORDER(n)
        report "dispatch " & integer'image(n) & " got job " & integer'image(job_out.id)
        severity error;
    end loop;
    finish;
  end process stimulus;
end architecture sim;
