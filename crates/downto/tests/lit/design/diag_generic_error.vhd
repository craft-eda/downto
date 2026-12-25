-- A generic whose default has an error is unknown, explained by that error
-- itself, and so is what depends on it: no warning is added (DS-12, LRM
-- 6.5.6.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the value of generic depth: error, DT0400 at t.vhd:50..51: value 0 is outside the range 1 to 2147483647 of positive (in instance :top)
-- CHECK-NEXT:   unknown 1: the subtype of port d: error, DT0400 at t.vhd:50..51: value 0 is outside the range 1 to 2147483647 of positive (in instance :top)
-- CHECK-NEXT:   generic depth : type 0 = unknown 0 at
-- CHECK-NEXT:   port d : in unknown 1, unresolved at
-- CHECK: t.vhd:50..51: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (
    depth : positive := 0);
  port (
    d : in bit_vector(depth - 1 downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
