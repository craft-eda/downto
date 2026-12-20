-- A multiple object declaration is a sequence of single object declarations
-- (LRM 6.4.2.1). The copy that declares b uses b inside its own declaration, so
-- the reference is an error and never the outer constant b; after the list, b
-- denotes the variable.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 123..124 b -> unresolved
-- CHECK: 154..155 b -> work.e(a).process#1.b@variable
-- CHECK: e.vhd:123..124: error[DT0213]: b is used before its declaration
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  constant b : integer := 1;
begin
  process
    variable a, b : integer := b;
    variable z : integer := b;
  begin
    wait;
  end process;
end architecture;
