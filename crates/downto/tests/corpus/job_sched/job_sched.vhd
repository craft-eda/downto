library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.job_pkg.all;
use work.job_queue_pkg.all;

entity job_sched is
  generic (WORKERS : positive range 1 to 8 := 2);
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    submit    : in  std_ulogic;
    job_in    : in  job_t;
    idle      : in  std_ulogic_vector(WORKERS - 1 downto 0);
    dispatch  : out std_ulogic_vector(WORKERS - 1 downto 0);
    job_out   : out job_t;
    backlog   : out natural range 0 to CAPACITY;
    full      : out std_ulogic
  );
end entity job_sched;

architecture rtl of job_sched is
  function rank8 is new rank generic map (LEVELS => 8);

  function worst_rank(depth : natural) return natural is
  begin
    return rank8((priority => 0, id => 255, arrival => depth));
  end function;

  constant WORST : natural := worst_rank(CAPACITY);
begin
  assert WORST = 7 * 256 + 255 severity failure;

  schedule : process (clk) is
    variable queue : queue_t := EMPTY_QUEUE;
    variable job   : job_t;
    variable given : boolean;
  begin
    if rising_edge(clk) then
      dispatch <= (others => '0');
      if rst = '1' then
        queue := EMPTY_QUEUE;
      else
        if submit = '1' and not is_full(queue) then
          push(queue, job_in);
        end if;
        given := false;
        for w in idle'range loop
          if idle(w) = '1' and queue.count > 0 and not given then
            pop(queue, job);
            job_out     <= job;
            dispatch(w) <= '1';
            given       := true;
          end if;
        end loop;
      end if;
      backlog <= queue.count;
      full    <= '1' when is_full(queue) else '0';
    end if;
  end process schedule;
end architecture rtl;
