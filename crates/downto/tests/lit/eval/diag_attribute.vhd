-- DT0405 marks attribute restrictions (LRM 16.2.2): 'SUCC, 'PRED, 'LEFTOF
-- and 'RIGHTOF past the ends, 'VAL and 'POS outside the prefix subtype,
-- and 'VALUE of text that is no value of the subtype (5.7), such as an
-- integer literal beyond INTEGER. The ok_ constants are the clean twins.
-- NVC 1.23.1 and GHDL 6.1.0 reject every bad_ constant alone, except that
-- both accept bad_pos and GHDL crashes on bad_value_exp.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type work.p.state = range idle to stop
-- CHECK-NEXT:   subtype work.p.active = range run to stop
-- CHECK-NEXT:   constant work.p.ok_succ = stop
-- CHECK-NEXT:   constant work.p.bad_succ : error
-- CHECK-NEXT:   constant work.p.bad_pred : error
-- CHECK-NEXT:   constant work.p.bad_leftof : error
-- CHECK-NEXT:   constant work.p.bad_rightof : error
-- CHECK-NEXT:   constant work.p.bad_val : error
-- CHECK-NEXT:   constant work.p.bad_pos : error
-- CHECK-NEXT:   constant work.p.ok_value = 10
-- CHECK-NEXT:   constant work.p.bad_value : error
-- CHECK-NEXT:   constant work.p.bad_value_range : error
-- CHECK-NEXT:   constant work.p.bad_value_exp : error
-- CHECK-NEXT:   constant work.p.bad_enum : error
-- CHECK-NEXT: t.vhd:171..187: error[DT0405]: state'succ(stop) has no value
-- CHECK-NEXT: t.vhd:220..236: error[DT0405]: state'pred(idle) has no value
-- CHECK-NEXT: t.vhd:271..289: error[DT0405]: state'leftof(idle) has no value
-- CHECK-NEXT: t.vhd:325..345: error[DT0405]: active'rightof(stop) has no value
-- CHECK-NEXT: t.vhd:377..389: error[DT0405]: state'val(3) has no value: the position is outside idle to stop
-- CHECK-NEXT: t.vhd:434..438: error[DT0405]: the argument idle of active'pos is outside its range run to stop
-- CHECK-NEXT: t.vhd:543..547: error[DT0405]: "1O" is not the string representation of a value of natural
-- CHECK-NEXT: t.vhd:604..608: error[DT0405]: natural'value("-1") is -1, outside the range 0 to 2147483647
-- CHECK-NEXT: t.vhd:663..684: error[DT0405]: "1E99999999999999999" is not the string representation of a value of integer
-- CHECK-NEXT: t.vhd:730..736: error[DT0405]: "halt" is not the string representation of a value of state
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type state is (idle, run, stop);
  subtype active is state range run to stop;
  constant ok_succ : state := state'succ(run);
  constant bad_succ : state := state'succ(stop);
  constant bad_pred : state := state'pred(idle);
  constant bad_leftof : state := state'leftof(idle);
  constant bad_rightof : state := active'rightof(stop);
  constant bad_val : state := state'val(3);
  constant bad_pos : natural := active'pos(idle);
  constant ok_value : natural := natural'value("10");
  constant bad_value : natural := natural'value("1O");
  constant bad_value_range : natural := natural'value("-1");
  constant bad_value_exp : integer := integer'value("1E99999999999999999");
  constant bad_enum : state := state'value("halt");
end package;
