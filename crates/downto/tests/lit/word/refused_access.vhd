-- A concurrent assignment reads what an access value designates through the
-- result of a function with a body, which is refused with `side_effect` where the
-- function declares a variable of the type. A comparison of two
-- `null` is static. The design knows all of these and the process, so the other
-- drivers have their items. It does not know an allocator, which leaves no items
-- beside it (WS-2, WS-12, LRM 5.4, 8.1, 9.3.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.allocates(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know a part of a condition of the assignment
-- CHECK-NEXT: without item: c
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of o
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of b: unknown; unresolved
-- CHECK-NEXT: sources of o: process 1, unknown; unresolved
-- CHECK-NEXT: sources of c: process 0, unknown; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign d : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign e : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: an access value, a file or a protected object is used
-- CHECK-NEXT: without item: q
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: an access value, a file or a protected object is read
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign u : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign o : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: sources of o: item 3; unresolved
-- CHECK-NEXT: sources of q: process 2; unresolved
-- CHECK-NEXT: sources of t: process 3; unresolved
-- CHECK-NEXT: sources of u: item 2; unresolved
-- CHECK-NEXT: sources of d: item 0; unresolved
-- CHECK-NEXT: sources of e: item 1; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of a condition of the assignment reads or makes an access value, which is not lowered (in work.allocates(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of c has no item: the design does not know a part of a condition of the assignment (in work.allocates(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: a part of a condition of the assignment reads or makes an access value, which is not lowered (in work.allocates(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: the design has something it does not know, which can read the activity of o (in work.allocates(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0703]: the driver of q has no item: an access value, a file or a protected object is used (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0703]: the driver of t has no item: an access value, a file or a protected object is read (in work.top(rtl))
-- FILE: t.vhd
package p is
  type int_ptr is access integer;
end package;
use work.p.all;
entity allocates is
  port (a : in integer; b : in bit; o : out bit);
end entity;
architecture rtl of allocates is
  signal c : bit;
begin
  c <= '1' when int_ptr'(new integer'(a)) = null else '0';
  o <= b;
end architecture;
use work.p.all;
entity top is
  port (a : in integer; b : in bit; o : out bit);
end entity;
architecture rtl of top is
  signal q, t, u : integer;
  signal d, e : bit;
  impure function made(x : integer) return int_ptr is
    variable y : int_ptr;
  begin
    y.all := x;
    return y;
  end function;
begin
  d <= '1' when int_ptr'(null) = null else b;
  e <= b when int_ptr'(null) /= null else '0';
  q <= made(a).all;
  process (a)
    variable x : int_ptr;
  begin
    if x /= null then
      t <= x.all;
    end if;
    x := null;
  end process;
  u <= a;
  o <= b;
  i : entity work.allocates port map (a, b, open);
end architecture;
