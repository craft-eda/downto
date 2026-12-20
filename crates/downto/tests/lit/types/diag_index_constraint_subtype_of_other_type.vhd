-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.state : enumeration (idle, load, run, done)
-- CHECK-NEXT: implicit "=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.state, work.p.state return work.p.state]
-- CHECK-NEXT: implicit maximum [work.p.state, work.p.state return work.p.state]
-- CHECK-NEXT: implicit to_string [work.p.state return std.standard.string]
-- CHECK-NEXT: literal work.p.idle : work.p.state
-- CHECK-NEXT: literal work.p.load : work.p.state
-- CHECK-NEXT: literal work.p.run : work.p.state
-- CHECK-NEXT: literal work.p.done : work.p.state
-- CHECK-NEXT: subtype work.p.by_state : std.standard.bit_vector(state)
-- CHECK-NEXT: t.vhd:87..92: error[DT0309]: the index constraint is a range of state, but must be of integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type state is (idle, load, run, done);
  subtype by_state is bit_vector(state);
end;
