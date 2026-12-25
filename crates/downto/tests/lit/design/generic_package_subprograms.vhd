-- The generic subprograms of a generic package denote those of its actual:
-- through an alias, another generic package, a package within a package
-- instance, and as the actual of a further generic (DS-3, LRM 6.5.4, 6.5.5,
-- 6.6.3). Whether an operator conforms where only a generic package gives its
-- type is not decided, so what `same` denotes in the innermost unit is
-- unknown (DS-12).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: unknown 0: what generic subprogram same denotes: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what generic subprogram same denotes is not elaborated (in work.leaf(rtl))
-- CHECK-NEXT: generic p : package is new work.calls (item_t : type is type 0; w : type 1 = 3; step : subprogram is work.top(rtl).own[std.standard.integer return std.standard.integer]; same : subprogram is unknown 0; next_one : subprogram is predefined unary Abs of std.standard.integer) at
-- CHECK-NEXT: generic pick : subprogram is work.top(rtl).own[std.standard.integer return std.standard.integer] at
-- CHECK: unit 1: work.mid(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: generic q : package is new work.calls (item_t : type is type 0; w : type 1 = 2; step : subprogram is work.top(rtl).own[std.standard.integer return std.standard.integer]; same : subprogram is predefined binary Lt of std.standard.bit; next_one : subprogram is predefined unary Abs of std.standard.integer) at
-- CHECK-NEXT: constant w of work.mid(rtl).again : type 1 = 3 at
-- CHECK-NEXT: instance a in block 0: unit 0 at
-- CHECK: unit 2: work.leaf(rtl)
-- CHECK: type 0: item_t = work.top(rtl).o.item_t enumeration (a, b) range a to b
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: unknown 0: what generic subprogram same denotes: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what generic subprogram same denotes is not elaborated (in work.leaf(rtl))
-- CHECK-NEXT: generic p : package is new work.calls (item_t : type is type 0; w : type 1 = 3; step : subprogram is work.top(rtl).o.own[std.standard.integer return std.standard.integer]; same : subprogram is unknown 0; next_one : subprogram is predefined unary Minus of std.standard.integer) at
-- CHECK-NEXT: generic pick : subprogram is work.top(rtl).o.own[std.standard.integer return std.standard.integer] at
-- CHECK: unit 3: work.mid(rtl)
-- CHECK: type 0: item_t = work.top(rtl).o.item_t enumeration (a, b) range a to b
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: generic q : package is new work.calls (item_t : type is type 0; w : type 1 = 2; step : subprogram is work.top(rtl).o.own[std.standard.integer return std.standard.integer]; same : subprogram is predefined binary Eq of work.top(rtl).o.item_t; next_one : subprogram is predefined unary Minus of std.standard.integer) at
-- CHECK-NEXT: constant w of work.mid(rtl).again : type 1 = 3 at
-- CHECK-NEXT: instance a in block 0: unit 2 at
-- CHECK: unit 4: work.leaf(rtl)
-- CHECK: generic p : package is work.outer2.inner at
-- CHECK-NEXT: generic pick : subprogram is work.outer2.own[std.standard.integer return std.standard.integer] at
-- CHECK: unit 5: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: generic n : type 0 = 2 at
-- CHECK-NEXT: constant w of work.top(rtl).c : type 0 = 2 at
-- CHECK-NEXT: constant w of work.top(rtl).o : type 0 = 2 at
-- CHECK-NEXT: constant w of work.top(rtl).o.inner : type 0 = 2 at
-- CHECK-NEXT: instance u in block 0: unit 1 at
-- CHECK-NEXT: instance v in block 0: unit 3 at
-- CHECK-NEXT: instance l in block 0: unit 4 at
-- FILE: t.vhd
package calls is
  generic (
    type item_t;
    w : natural;
    function step (x : natural) return natural;
    function same (l, r : item_t) return boolean;
    function next_one (x : integer) return integer is <>);
end package;
package outer is
  generic (
    w : natural);
  function own (x : natural) return natural;
  type item_t is (a, b);
  package inner is new work.calls generic map (item_t, w, own, "=", "-");
end package;
package outer2 is new work.outer generic map (w => 2);
entity leaf is
  generic (
    package p is new work.calls generic map (<>);
    function pick (x : natural) return natural);
end entity;
architecture rtl of leaf is
begin
end architecture;
entity mid is
  generic (
    package q is new work.calls generic map (<>));
end entity;
architecture rtl of mid is
  package again is new work.calls generic map (q.item_t, q.w + 1, q.step, q.same, q.next_one);
begin
  a : entity work.leaf generic map (p => again, pick => again.step);
end architecture;
entity top is
  generic (
    n : natural := 2);
end entity;
architecture rtl of top is
  function own (x : natural) return natural is
  begin
    return x + n;
  end function;
  alias also is own [natural return natural];
  package c is new work.calls generic map (bit, n, also, "<", "abs");
  package o is new work.outer generic map (w => n);
begin
  u : entity work.mid generic map (q => c);
  v : entity work.mid generic map (q => o.inner);
  l : entity work.leaf generic map (p => work.outer2.inner, pick => work.outer2.inner.step);
end architecture;
