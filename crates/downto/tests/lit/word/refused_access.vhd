-- A concurrent assignment reads what an access value designates only through the
-- result of a function, so it is refused for the function: with `unknown` for one
-- with a body and `foreign` for one outside VHDL, which both stand before
-- `side_effect` in the list. A comparison of two `null` is static. The design
-- knows all of these and the process, so the other drivers have their items. It
-- does not know an allocator, which leaves no items beside it (WS-2, WS-12, LRM
-- 5.4, 8.1, 9.3.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.allocates(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know a part of a condition of the assignment
-- CHECK-NEXT: without item: c
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of o
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign d : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign e : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a call of a function with a body is not lowered by this version of the stage
-- CHECK-NEXT: without item: q
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: work.p.given[return work.p.int_ptr] has no body in VHDL
-- CHECK-NEXT: without item: r
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a call of a function with a body is not lowered by this version of the stage
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process statement is not lowered by this version of the stage
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign u : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign o : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of a condition of the assignment reads or makes an access value, which is not lowered (in work.allocates(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of c has no item: the design does not know a part of a condition of the assignment (in work.allocates(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: a part of a condition of the assignment reads or makes an access value, which is not lowered (in work.allocates(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: the design has something it does not know, which can read the activity of o (in work.allocates(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q has no item: a call of a function with a body is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of r has no item: work.p.given[return work.p.int_ptr] has no body in VHDL (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s has no item: a call of a function with a body is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of t has no item: a process statement is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
package p is
  type int_ptr is access integer;
  impure function given return int_ptr;
  attribute foreign of given : function is "given";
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
  signal q, r, s, t, u : integer;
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
  r <= given.all;
  s <= made(a).all + given.all;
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
