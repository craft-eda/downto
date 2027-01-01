-- A register starts with the default value of its object, which is where the
-- object is. If the design does not know that value, the driver by an external
-- name is refused, and one of another signal beside it is not (WS-7, WS-11, WS-12,
-- LRM 6.4.2.3, 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: unknown 0: the initial value of signal s: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the initial value of signal s is not evaluated (attribute) (in work.leaf(rtl))
-- CHECK-NEXT: signal k : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 0, unresolved = unknown 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal t : type 0, unresolved = '1' at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of k: unknown; unresolved
-- CHECK-NEXT: sources of s: external in :top:u by :top, unknown; unresolved
-- CHECK-NEXT: sources of t: external in :top:u by :top, unknown; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port c : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:u:t : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the default value of the object of an external name is not known
-- CHECK-NEXT: without item: :top:u:s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register :top:u:t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' to '1': d
-- CHECK-NEXT: initial: 1, given
-- CHECK-NEXT: sources of c: unknown; unresolved
-- CHECK-NEXT: sources of d: unknown; unresolved
-- CHECK-NEXT: sources of :top:u:s: process 0, unknown; unresolved
-- CHECK-NEXT: sources of :top:u:t: item 0, unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the initial value of signal s is not evaluated (attribute) (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of :top:u:s has no item: the default value of the object of an external name is not known (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
  attribute first : bit;
  signal k : bit;
  attribute first of k : signal is '1';
  signal s : bit := k'first;
  signal t : bit := '1';
begin
end architecture;
entity top is
  port (c, d : in bit);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  process (c)
  begin
    if c = '1' and c'event then
      << signal u.s : bit >> <= d;
    end if;
  end process;
  process (c)
  begin
    if c = '1' and c'event then
      << signal u.t : bit >> <= d;
    end if;
  end process;
end architecture;
