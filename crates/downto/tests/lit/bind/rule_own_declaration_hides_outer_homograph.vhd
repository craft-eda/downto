-- The scope of a declaration begins at the start of the declaration, while it
-- is visible only after its end (LRM 12.2, 12.3): inside its own initial value
-- the inner c hides the outer c and is not yet visible, so the use is an error
-- rather than a reference to the outer constant.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 120..121 c -> unresolved
-- CHECK: e.vhd:120..121: error[DT0213]: c is used before its declaration
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  constant c : integer := 1;
begin
  process
    constant c : integer := c + 1;
  begin
    wait;
  end process;
end architecture;
