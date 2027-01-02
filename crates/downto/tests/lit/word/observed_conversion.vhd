-- A conversion function in a port map is evaluated again whenever the net is active
-- (LRM 14.7.3.3, 14.7.3.4). Where it is not pure, each such time can give another
-- value, so what goes through it is observed: `s` and `t` for an instance, and `u`
-- for a block. A pure function and a type conversion need nothing: `v` and `w` have
-- their items (WS-2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.sub(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: p
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK: unit 1: work.number(rtl)
-- CHECK: unit 2: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of t
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of u
-- CHECK-NEXT: without item: u
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign v : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign w : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: i
-- CHECK-NEXT: sources of y: instance 0 connection 1; unresolved
-- CHECK-NEXT: sources of z: instance 2 connection 1; unresolved
-- CHECK-NEXT: sources of s: process 0; unresolved
-- CHECK-NEXT: sources of t: process 1; unresolved
-- CHECK-NEXT: sources of u: process 2; unresolved
-- CHECK-NEXT: sources of v: item 0; unresolved
-- CHECK-NEXT: sources of w: item 1; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design reads the activity of s (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of t has no item: the design reads the activity of t (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of u has no item: the design reads the activity of u (in work.top(rtl))
-- FILE: t.vhd
entity sub is port (p : in bit; q : out bit); end entity;
architecture rtl of sub is
begin
  q <= p;
end architecture;
entity number is port (n : in natural); end entity;
architecture rtl of number is
begin
end architecture;
entity top is
  port (a, b : in bit; i : in integer; y, z : out bit);
end entity;
architecture rtl of top is
  signal s, t, u, v : bit;
  signal w : integer;
  impure function other(x : bit) return bit is
  begin
    return x xor b;
  end function;
  impure function timed(x : bit) return bit is
  begin
    return bit'val((now / 1 ns) mod 2);
  end function;
  function inverse(x : bit) return bit is
  begin
    return not x;
  end function;
begin
  s <= a;
  t <= a;
  u <= a;
  v <= a;
  w <= i;
  c : entity work.sub port map (p => other(s), q => y);
  d : entity work.sub port map (p => timed(t), q => open);
  e : block
    port (p : in bit);
    port map (p => other(u));
  begin
  end block;
  f : entity work.sub port map (p => inverse(v), q => z);
  g : entity work.number port map (n => natural(w));
end architecture;
