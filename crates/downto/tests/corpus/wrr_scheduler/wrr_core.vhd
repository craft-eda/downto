-- Weighted round-robin scheduler. A queue keeps the grant while it requests
-- and has credit; then the next eligible queue in round-robin order takes
-- over. When no requesting queue has credit left, every queue is refilled
-- to its weight.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.sched_pkg.all;

entity wrr_scheduler is
  generic (
    QUEUES  : positive       := 4;
    WEIGHTS : weight_array_t := (4, 2, 1, 1));
  port (
    clk, rst    : in  std_ulogic;
    req         : in  std_ulogic_vector(0 to QUEUES - 1);
    grant       : out std_ulogic_vector(0 to QUEUES - 1);
    grant_idx   : out natural range 0 to QUEUES - 1;
    grant_valid : out std_ulogic;
    refills     : out natural);
end entity wrr_scheduler;

architecture rtl of wrr_scheduler is
  type credit_array_t is array (0 to QUEUES - 1) of weight_t;

  function initial_credits return credit_array_t is
    variable c : credit_array_t;
  begin
    for q in c'range loop
      c(q) := WEIGHTS(WEIGHTS'low + q);
    end loop;
    return c;
  end function initial_credits;

  constant FULL : credit_array_t := initial_credits;

  signal credits : credit_array_t := FULL;
  signal current : natural range 0 to QUEUES - 1 := 0;
  signal refill_count : natural := 0;
begin
  assert WEIGHTS'length = QUEUES
    report "wrr_scheduler: " & natural'image(WEIGHTS'length) & " weights for "
           & natural'image(QUEUES) & " queues"
    severity failure;

  schedule : process (clk) is
    variable c        : credit_array_t;
    variable has      : std_ulogic_vector(0 to QUEUES - 1);
    variable eligible : std_ulogic_vector(0 to QUEUES - 1);
    variable pick     : integer;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        credits      <= FULL;
        current      <= 0;
        grant        <= (others => '0');
        grant_valid  <= '0';
        refill_count <= 0;
      else
        c := credits;
        for q in has'range loop
          has(q) := '1' when c(q) > 0 else '0';
        end loop;
        eligible := req and has;
        if or req = '1' and or eligible = '0' then
          c := FULL;
          refill_count <= refill_count + 1;
          for q in has'range loop
            has(q) := '1' when c(q) > 0 else '0';
          end loop;
          eligible := req and has;
        end if;
        pick := rr_pick(eligible, current);
        if pick >= 0 then
          c(pick)     := c(pick) - 1;
          current     <= pick;
          grant       <= one_hot(pick, QUEUES);
          grant_idx   <= pick;
          grant_valid <= '1';
        else
          grant       <= (others => '0');
          grant_valid <= '0';
        end if;
        credits <= c;
      end if;
    end if;
  end process schedule;

  refills <= refill_count;
end architecture rtl;
