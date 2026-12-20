-- A name with no visible declaration is reported once, at the use.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 78..82 nope -> unresolved
-- CHECK: e.vhd:78..82: error[DT0206]: nope is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  s <= nope;
end architecture;
