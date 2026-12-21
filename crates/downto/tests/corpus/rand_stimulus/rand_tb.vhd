-- Constrained-random test of the saturating ALU. Operations and operands
-- come from a protected generator; corner values are mixed in through
-- instances of generic subprograms. Every result is compared with the
-- reference model and the operation histogram must cover every operation.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library stim_lib;
use stim_lib.rand_pkg.all;

use work.sat_alu_pkg.all;

entity rand_tb is
  generic (
    WIDTH  : positive := 12;
    VECTORS : positive := 400;
    SEED1  : positive := 1;
    SEED2  : positive := 77
  );
end entity rand_tb;

architecture sim of rand_tb is
  constant PERIOD : time := 10 ns;

  -- Instances of the generic subprograms. GHDL 6.1.0 crashes on these in a
  -- package or a process declarative part, so they live here.
  function choose_int is new choose generic map (item_t => integer);
  function choose_op is new choose generic map (item_t => alu_op_t);
  function clamp_int is new clamp generic map (t => integer);
  function larger is new max_of generic map (t => integer);
  procedure swap_int is new swap generic map (item_t => integer);

  signal clk       : std_ulogic := '0';
  signal in_valid  : std_ulogic := '0';
  signal op        : alu_op_t   := OP_PASS;
  signal a, b      : signed(WIDTH - 1 downto 0) := (others => '0');
  signal out_valid : std_ulogic;
  signal result    : signed(WIDTH - 1 downto 0);
  signal saturated : std_ulogic;
  signal finished  : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not finished;

  dut : entity work.sat_alu
    generic map (WIDTH => WIDTH)
    port map (clk => clk, in_valid => in_valid, op => op, a => a, b => b,
              out_valid => out_valid, result => result, saturated => saturated);

  stimulus : process is
    constant HI : integer := 2 ** (WIDTH - 1) - 1;
    constant LO : integer := -2 ** (WIDTH - 1);

    variable rng       : rng_t;
    variable hist      : histogram_t(0 to alu_op_t'pos(alu_op_t'high)) := (others => 0);
    variable sat_count : natural := 0;
    variable x, y      : integer;
    variable want      : integer;
    variable want_sat  : boolean;
    variable cur_op    : alu_op_t;
    variable widest    : natural := 0;
  begin
    rng.seed(SEED1, SEED2);
    wait until falling_edge(clk);
    for n in 1 to VECTORS loop
      cur_op := alu_op_t'val(rng.int_in(0, alu_op_t'pos(alu_op_t'high)));
      -- One vector in twenty becomes OP_PASS.
      cur_op := choose_op(cur_op, OP_PASS, rng.chance(5));
      x      := rng.int_in(LO, HI);
      y      := rng.int_in(LO, HI);
      x      := choose_int(x, HI, rng.chance(10));
      y      := choose_int(y, LO, rng.chance(10));
      if rng.chance(15) then
        swap_int(x, y);
      end if;
      x := clamp_int(x, LO, HI);
      y := clamp_int(y, LO, HI);

      op       <= cur_op;
      a        <= to_signed(x, WIDTH);
      b        <= to_signed(y, WIDTH);
      in_valid <= '1';
      hist(alu_op_t'pos(cur_op)) := hist(alu_op_t'pos(cur_op)) + 1;

      wait until rising_edge(clk);
      wait until falling_edge(clk);

      want     := model(cur_op, x, y, WIDTH);
      want_sat := false;
      case cur_op is
        when OP_ADD     => want_sat := x + y /= want;
        when OP_SUB     => want_sat := x - y /= want;
        when OP_ABSDIFF => want_sat := abs (x - y) /= want;
        when OP_NEG     => want_sat := -x /= want;
        when others     => null;
      end case;
      widest := larger(widest, abs want);

      assert out_valid = '1' report "out_valid low" severity failure;
      assert to_integer(result) = want
        report alu_op_t'image(cur_op) & "(" & integer'image(x) & ", " & integer'image(y)
          & ") = " & integer'image(to_integer(result)) & ", expected " & integer'image(want)
        severity failure;
      assert (saturated = '1') = want_sat
        report alu_op_t'image(cur_op) & ": saturated flag " & std_ulogic'image(saturated)
        severity failure;
      if want_sat then
        sat_count := sat_count + 1;
      end if;
    end loop;
    in_valid <= '0';

    for i in hist'range loop
      report alu_op_t'image(alu_op_t'val(i)) & " x" & integer'image(hist(i));
      assert hist(i) > 0
        report "operation " & alu_op_t'image(alu_op_t'val(i)) & " never drawn" severity failure;
    end loop;
    assert total(hist) = VECTORS severity failure;
    assert sat_count > 0 report "no saturating vector" severity failure;
    assert widest <= 2 ** (WIDTH - 1) severity failure;
    report integer'image(rng.draws) & " draws, " & integer'image(sat_count) & " saturated";
    report "rand_stimulus: PASS";
    finished <= true;
    wait for PERIOD;
    std.env.finish;
  end process stimulus;
end architecture sim;
