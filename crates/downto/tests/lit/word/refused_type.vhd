-- A physical or floating-point value that is not static has no item, wherever in
-- an expression it stands: chosen by a condition or selector, under a type
-- conversion, whose rounding LRM 9.3.6 leaves open in part, in an index, a
-- condition or a selector, or as an element of what a name goes through. A
-- static one has (WS-3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 12 : type 17 = type 17'((w(0), '1'))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: r
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: r2
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: p
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: v
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign r3 : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 1.0
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign r4 : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 1.0
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: i
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: w
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: j
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: k
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: c
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: l
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: m
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: e
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (2 + w(0))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4
-- CHECK-NEXT: item 3: assign f : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 12.b
-- CHECK-NEXT: item 4: assign q2 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 12.i
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign x : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (1, 2) (0 to 1)
-- CHECK-NEXT: sources of r: process 0; unresolved
-- CHECK-NEXT: sources of r2: process 2; unresolved
-- CHECK-NEXT: sources of r3: item 0; unresolved
-- CHECK-NEXT: sources of r4: item 1; unresolved
-- CHECK-NEXT: sources of t: process 1; unresolved
-- CHECK-NEXT: sources of p: process 3; unresolved
-- CHECK-NEXT: sources of v: process 4; unresolved
-- CHECK-NEXT: sources of w: process 8; unresolved
-- CHECK-NEXT: sources of x: item 5; unresolved
-- CHECK-NEXT: sources of i: process 7; unresolved
-- CHECK-NEXT: sources of j: process 9; unresolved
-- CHECK-NEXT: sources of k: process 10; unresolved
-- CHECK-NEXT: sources of l: process 12; unresolved
-- CHECK-NEXT: sources of m: process 14; unresolved
-- CHECK-NEXT: sources of c: process 11; unresolved
-- CHECK-NEXT: sources of d: process 13; unresolved
-- CHECK-NEXT: sources of e: process 15; unresolved
-- CHECK-NEXT: sources of f: item 3; unresolved
-- CHECK-NEXT: sources of q: item 2; unresolved
-- CHECK-NEXT: sources of q2: item 4; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of r has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of t has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of r2 has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of p has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of v has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of i has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of w has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of j has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of k has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of c has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of l has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of d has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of m has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of e has no item: a physical or floating-point value is not static (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (n : integer := 2);
  port (b : in bit);
end entity;
architecture rtl of top is
  type pair is record r : real; b : bit; end record;
  type reals is array (0 to 1) of real;
  signal r, r2, r3, r4 : real;
  signal t : time;
  signal p : pair;
  signal v : reals;
  type integers is array (0 to 1) of integer;
  signal w, x : integers;
  signal i, j, k, l, m : integer;
  signal c, d, e, f : bit;
  signal q, q2 : integer;
  type int_bit is record i : integer; b : bit; end record;
  constant kp : pair := (1.0, '1');
  constant kv : reals := (1.0, 2.0);
begin
  r <= 1.0 when b = '1' else 2.0;
  t <= 1 ns when b = '1' else 2 ns;
  with b select r2 <= 1.0 when '0', 2.0 when '1';
  p <= (1.0, '0') when b = '1' else (2.0, '1');
  v <= (1.0, 2.0) when b = '1' else (2.0, 1.0);
  r3 <= 1.0 when n = 2 else 2.0;
  r4 <= 1.0;
  i <= integer(r);
  w <= integers(v);
  j <= integer(p.r) + 1;
  k <= integer(v(0));
  with integer(r) select c <= '1' when 1, '0' when others;
  l <= w(integer(r));
  d <= '1' when integer(t / 1 ns) = 1 else '0';
  m <= integer(r) after 1 ns, 2 after 2 ns;
  e <= p.b;
  q <= integer(kv(1)) + w(0);
  (q2, f) <= int_bit'(w(0), kp.b);
  x <= integers(kv);
end architecture;
