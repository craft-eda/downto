-- Imported enumeration literals are overloadable and all made directly
-- visible (LRM 4.5.2, 12.4 c).
-- RUN: downto bind --candidates --unit work.e e.vhd | FileCheck %s
-- CHECK: 162..164 t1 -> work.p.t1@type
-- CHECK-NEXT: 168..172 idle -> overloaded(2)
-- CHECK-NEXT: work.p.idle@literal
-- CHECK-NEXT: work.q.idle@literal
-- CHECK-NEXT: 178..180 t2 -> work.q.t2@type
-- CHECK-NEXT: 184..188 done -> work.q.done@literal
-- FILE: e.vhd
package p is
  type t1 is (idle, busy);
end package;
package q is
  type t2 is (idle, done);
end package;
use work.p.all;
use work.q.all;
entity e is
  port (x : t1 := idle; y : t2 := done);
end entity;
