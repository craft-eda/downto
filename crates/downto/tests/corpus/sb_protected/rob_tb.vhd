-- Drives the reorder buffer with requests, completes them out of order from
-- a pool of outstanding tags, and checks in-order retirement with a
-- protected scoreboard. Retirement latency goes to a protected statistics
-- collector.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library rob_lib;
use rob_lib.rob_pkg.all;
use rob_lib.scoreboard_pkg.all;

entity rob_tb is
  generic (
    TAG_BITS : positive := 3;
    REQUESTS : positive := 120;
    SEED     : positive := 5
  );
end entity rob_tb;

architecture sim of rob_tb is
  constant PERIOD : time     := 8 ns;
  constant SLOTS  : positive := 2 ** TAG_BITS;

  shared variable board   : scoreboard_t;
  shared variable latency : stats_t;

  signal clk  : std_ulogic := '0';
  signal rst  : std_ulogic := '1';
  signal done : boolean    := false;

  signal alloc_req, alloc_grant : std_ulogic := '0';
  signal alloc_tag, rsp_tag     : unsigned(TAG_BITS - 1 downto 0);
  signal rsp_valid              : std_ulogic := '0';
  signal rsp_data, ret_data     : std_ulogic_vector(31 downto 0);
  signal ret_valid, ret_ready   : std_ulogic := '0';
  signal ret_tag                : unsigned(TAG_BITS - 1 downto 0);
  signal occupancy              : natural range 0 to SLOTS;

  -- Requests granted but not yet answered, by tag, with their sequence.
  type outstanding_t is array (0 to SLOTS - 1) of integer;
  signal outstanding : outstanding_t := (others => -1);
  signal issued      : natural := 0;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity rob_lib.reorder_buf
    generic map (TAG_BITS => TAG_BITS, WIDTH => 32)
    port map (
      clk => clk, rst => rst,
      alloc_req => alloc_req, alloc_grant => alloc_grant, alloc_tag => alloc_tag,
      rsp_valid => rsp_valid, rsp_tag => rsp_tag, rsp_data => rsp_data,
      ret_valid => ret_valid, ret_ready => ret_ready, ret_tag => ret_tag, ret_data => ret_data,
      occupancy => occupancy);

  -- Allocation and completion share one process so that the pool of
  -- outstanding tags has a single driver.
  requester : process is
    variable state   : natural := SEED;
    variable pool    : outstanding_t := (others => -1);
    variable pick    : natural;
    variable waiting : natural := 0;
    variable count   : natural := 0;

    procedure step (variable s : inout natural) is
    begin
      s := (s * 75 + 74) mod 65537;
    end procedure step;
  begin
    rst <= '1';
    wait for 3 * PERIOD;
    rst <= '0';
    while count < REQUESTS or waiting > 0 loop
      step(state);
      alloc_req <= '1' when count < REQUESTS and state mod 4 /= 0 else '0';
      -- Answer one outstanding request, chosen pseudo-randomly, on most cycles.
      rsp_valid <= '0';
      step(state);
      if waiting > 0 and state mod 3 /= 0 then
        pick := state / 8 mod SLOTS;
        while pool(pick) < 0 loop
          pick := (pick + 1) mod SLOTS;
        end loop;
        rsp_valid <= '1';
        rsp_tag   <= to_unsigned(pick, TAG_BITS);
        rsp_data  <= payload(pool(pick));
        pool(pick) := -1;
        waiting    := waiting - 1;
      end if;
      wait until rising_edge(clk);
      if alloc_req = '1' and alloc_grant = '1' then
        pool(to_integer(alloc_tag)) := count;
        board.expect(to_integer(alloc_tag), payload(count));
        count   := count + 1;
        waiting := waiting + 1;
      end if;
      outstanding <= pool;
      issued      <= count;
    end loop;
    alloc_req <= '0';
    rsp_valid <= '0';
    wait;
  end process requester;

  retirer : process is
    variable retired : natural := 0;
    variable toggle  : boolean := false;
    variable started : time;
  begin
    wait until rst = '0';
    while retired < REQUESTS loop
      toggle    := not toggle;
      ret_ready <= '1' when toggle or retired mod 5 = 0 else '0';
      started   := board.oldest_issue;
      wait until rising_edge(clk);
      if ret_valid = '1' and ret_ready = '1' then
        board.check(to_integer(ret_tag), ret_data);
        latency.sample(now - started);
        retired := retired + 1;
      end if;
    end loop;
    ret_ready <= '0';
    wait until rising_edge(clk);
    board.final_report;
    assert board.matched = REQUESTS and board.mismatched = 0 and board.pending = 0
      report "scoreboard totals wrong" severity failure;
    assert occupancy = 0 report "slots still in use" severity failure;
    report "latency min " & time'image(latency.minimum) & " mean " & time'image(latency.mean)
      & " max " & time'image(latency.maximum) & " over " & integer'image(latency.count);
    assert latency.minimum >= PERIOD report "retired faster than one cycle" severity failure;
    report "sb_protected: PASS";
    done <= true;
    wait for PERIOD;
    std.env.finish;
  end process retirer;

  occupancy_bound : assert occupancy <= SLOTS and occupancy <= issued
    report "occupancy exceeds issued requests" severity failure;
end architecture sim;
