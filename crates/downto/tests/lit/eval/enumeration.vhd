-- Enumeration attributes (LRM 16.2.2), 'IMAGE and 'VALUE with surrounding
-- spaces, any letter case and an exponent (5.7, 15.5.2), the least and
-- greatest values of a 64-bit type, short-circuit
-- "and" whose right operand is never evaluated (9.2.2), the condition
-- operator (9.2.9) and TO_STRING (5.2.6). NVC 1.23.1 and GHDL 6.1.0
-- report the same values, except for zero_value and zero_time, where NVC
-- rejects the exponent and GHDL 6.1.0 crashes analysing either, and
-- big_low_based, where NVC rejects the based literal.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type work.p.state = range idle to stop
-- CHECK-NEXT:   subtype work.p.active = range run to stop
-- CHECK-NEXT:   constant work.p.s_succ = run
-- CHECK-NEXT:   constant work.p.s_pred = run
-- CHECK-NEXT:   constant work.p.s_leftof = idle
-- CHECK-NEXT:   constant work.p.s_rightof = stop
-- CHECK-NEXT:   constant work.p.s_pos = 2
-- CHECK-NEXT:   constant work.p.s_val = run
-- CHECK-NEXT:   constant work.p.s_low = run
-- CHECK-NEXT:   constant work.p.s_image = "run" (1 to 3)
-- CHECK-NEXT:   constant work.p.s_value = stop
-- CHECK-NEXT:   constant work.p.c_value = 'x'
-- CHECK-NEXT:   constant work.p.zero_value = 0
-- CHECK-NEXT:   constant work.p.zero_time = 0 fs
-- CHECK-NEXT:   type work.p.big = range -9223372036854775808 to 9223372036854775807
-- CHECK-NEXT:   constant work.p.big_low = -9223372036854775808
-- CHECK-NEXT:   constant work.p.big_low_based = -9223372036854775808
-- CHECK-NEXT:   constant work.p.big_high = 9223372036854775807
-- CHECK-NEXT:   constant work.p.time_low = -9223372036854775808 fs
-- CHECK-NEXT:   constant work.p.real_low = -1.7976931348623157e308
-- CHECK-NEXT:   constant work.p.c_pos = 65
-- CHECK-NEXT:   constant work.p.b_and = false
-- CHECK-NEXT:   constant work.p.b_xnor = false
-- CHECK-NEXT:   constant work.p.b_short = false
-- CHECK-NEXT:   constant work.p.bit_or = '1'
-- CHECK-NEXT:   constant work.p.bit_not = '0'
-- CHECK-NEXT:   constant work.p.cond = true
-- CHECK-NEXT:   constant work.p.cmp = true
-- CHECK-NEXT:   constant work.p.mx = run
-- CHECK-NEXT:   constant work.p.str = "run" (1 to 3)
-- CHECK-NEXT:   constant work.p.ch = "a" (1 to 1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type state is (idle, run, stop);
  subtype active is state range run to stop;
  constant s_succ : state := state'succ(idle);
  constant s_pred : state := state'pred(stop);
  constant s_leftof : state := state'leftof(run);
  constant s_rightof : state := state'rightof(run);
  constant s_pos : natural := state'pos(stop);
  constant s_val : state := state'val(1);
  constant s_low : state := active'low;
  constant s_image : string := state'image(run);
  constant s_value : state := state'value(" STOP ");
  constant c_value : character := character'value("'x'");
  constant zero_value : integer := integer'value("0E99999999999999999");
  constant zero_time : time := time'value("0E99999999999999999 ns");
  type big is range -9223372036854775807 - 1 to 9223372036854775807;
  constant big_low : big := big'value("-9223372036854775808");
  constant big_low_based : big := big'value("-16#8000_0000_0000_0000#");
  constant big_high : big := big'value("9223372036854775807");
  constant time_low : time := time'value("-9223372036854775808 fs");
  constant real_low : real := real'value("-1.7976931348623157e308");
  constant c_pos : natural := character'pos('A');
  constant b_and : boolean := true and false;
  constant b_xnor : boolean := true xnor false;
  constant b_short : boolean := false and (1 / 0 = 0);
  constant bit_or : bit := '0' or '1';
  constant bit_not : bit := not '1';
  constant cond : boolean := ?? '1';
  constant cmp : boolean := idle < stop;
  constant mx : state := maximum(idle, run);
  constant str : string := to_string(run);
  constant ch : string := to_string('a');
end package;
