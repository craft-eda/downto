-- A call of a method names the protected object, which can be of a package
-- (DS-10, LRM 5.6.2, 8.3). The body of the method is not given.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: counter = work.pack.counter protected
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: subprogram get: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: subprogram get is a method of a protected type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 1: subprogram next_one: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: subprogram next_one is a method of a protected type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: shared variable p1 : type 1 at
-- CHECK-NEXT: shared variable p2 : type 1 at
-- CHECK-NEXT: signal q1 : type 0, unresolved at
-- CHECK-NEXT: signal q2 : type 0, unresolved at
-- CHECK-NEXT: signal q3 : type 0, unresolved at
-- CHECK-NEXT: signal q4 : type 0, unresolved at
-- CHECK-NEXT: signal q5 : type 0, unresolved at
-- CHECK-NEXT: global 0 work.pack.outer : type 1 at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: q1 <= p1.unknown 0(i) : type 0
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: q2 <= (p2.unknown 0(i) + 1) : type 2
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: q3 <= global 0.unknown 0(p1.unknown 0(i)) : type 0
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: q4 <= p2.unknown 1() : type 0
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: q5 <= (global 0.unknown 1() + i) : type 2
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram get is a method of a protected type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram next_one is a method of a protected type, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
package pack is
  type counter is protected
    impure function get(i : integer) return integer;
    impure function next_one return integer;
  end protected;
  shared variable outer : counter;
end package;
package body pack is
  type counter is protected body
    impure function get(i : integer) return integer is
    begin
      return i;
    end function;
    impure function next_one return integer is
    begin
      return 1;
    end function;
  end protected body;
end package body;
use work.pack.all;
entity top is
  port (i : in integer);
end entity;
architecture rtl of top is
  shared variable p1, p2 : counter;
  signal q1, q2, q3, q4, q5 : integer;
begin
  q1 <= p1.get(i);
  q2 <= p2.get(i) + 1;
  q3 <= outer.get(p1.get(i));
  q4 <= p2.next_one;
  q5 <= work.pack.outer.next_one + i;
end architecture;
