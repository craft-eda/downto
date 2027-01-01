-- A signal of a package instance in a block is not followed by an external name, as
-- one of a package is not (DS-12, WS-12, LRM 4.9, 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: constant n of work.leaf(rtl).q : type 0 = 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s of work.leaf(rtl).q : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of s: unknown; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: the target: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the target is an external name of an object of a package in a block, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the target
-- CHECK-NEXT: sources of d: unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name of an object of a package in a block, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the process has no items: the design does not know the target (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the target is an external name of an object of a package in a block, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
package g is
  generic (n : natural);
  signal s : bit_vector(n downto 0);
end package;
entity leaf is
end entity;
architecture rtl of leaf is
  package q is new work.g generic map (1);
begin
end architecture;
entity top is
  port (d : in bit);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  << signal u.q.s : bit_vector(1 downto 0) >>(0) <= d;
end architecture;
