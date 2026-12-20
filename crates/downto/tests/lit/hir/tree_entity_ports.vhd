-- Port modes, default modes and classes, bus ports and default values.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 constant n in : (subtype natural) := 4 [mark natural]
-- CHECK-NEXT: 1 constant m in : (subtype integer) [mark integer]
-- CHECK-NEXT: 1 ports
-- CHECK-NEXT: 0 signal a in : (subtype bit) [mark bit]
-- CHECK-NEXT: 1 signal b out : (subtype bit) [mark bit]
-- CHECK-NEXT: 2 signal c inout : (subtype bit) := '1' [mark bit]
-- CHECK-NEXT: 3 signal d buffer : (subtype bit) [mark bit]
-- CHECK-NEXT: 4 signal f linkage : (subtype bit) [mark bit]
-- CHECK-NEXT: 5 signal g in : (subtype bit) [mark bit]
-- CHECK-NEXT: 6 signal h in : (subtype resolved_bit) bus [mark resolved_bit]
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
  generic (n : natural := 4; constant m : integer);
  port (
    a : in bit;
    b : out bit;
    c : inout bit := '1';
    d : buffer bit;
    f : linkage bit;
    g : bit;
    signal h : in resolved_bit bus
  );
end entity;
