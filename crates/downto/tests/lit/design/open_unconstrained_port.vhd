-- The index range of a port that has only a default expression to take it
-- from is an explicit unknown, in a unit, through a component and in a black
-- box (DS-4, DS-12, LRM 5.3.2.2, 6.5.6.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: unknown 0: the subtype of port mask: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port mask is not evaluated (unsupported) (in work.leaf(rtl))
-- CHECK-NEXT: port mask : in unknown 0, unresolved = unknown 0 at
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: unknown 0: the subtype of port mask: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port mask is not evaluated (unsupported) (in work.leaf(rtl))
-- CHECK-NEXT: port mask : in unknown 0, unresolved = unknown 0 at
-- CHECK: unit 2: work.top(rtl)
-- CHECK: unknown 0: the subtype of port mask of component leaf: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port mask of component leaf is not evaluated (unsupported) (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the subtype of port mask of component ip: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port mask of component ip is not evaluated (unsupported) (in work.top(rtl))
-- CHECK-NEXT: instance a in block 0: unit 0 at
-- CHECK-NEXT: port 0 => open
-- CHECK-NEXT: instance b in block 0: unit 1 [component work.top(rtl).leaf] at
-- CHECK-NEXT: port 0 => unknown 0
-- CHECK-NEXT: instance c in block 0: black box work.top(rtl).ip at
-- CHECK-NEXT: port mask : in unknown 1 = unknown 1
-- CHECK-NEXT: port 0 => open
-- FILE: t.vhd
entity leaf is
  port (
    mask : in bit_vector := "0101");
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (
      mask : in bit_vector := "0101");
  end component;
  component ip is
    port (
      mask : in bit_vector := "0101");
  end component;
begin
  a : entity work.leaf;
  b : leaf;
  c : ip;
end architecture;
