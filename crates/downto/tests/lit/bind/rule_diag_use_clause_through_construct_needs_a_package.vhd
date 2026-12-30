-- The prefix of the whole name in a use clause denotes a package or library
-- (LRM 12.4): neither the entity itself nor its constant does. What the
-- entity does not declare, or the architecture declares only later, cannot
-- be selected (LRM 12.3), and nor can a declaration of a block outside it
-- (LRM 8.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0215]: entity work.e is not a package or library
-- CHECK-NEXT: error[DT0215]: entity work.e is not a package or library
-- CHECK-NEXT: error[DT0215]: constant c is not a package or library
-- CHECK-NEXT: error[DT0214]: nope is not declared in entity work.e
-- CHECK-NEXT: error[DT0214]: nope is not declared in package inner
-- CHECK-NEXT: error[DT0214]: later is not declared in architecture work.e(a)
-- CHECK-NEXT: error[DT0215]: label b is not a package or library
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  constant c : integer := 1;
  package inner is
    constant k : integer := 2;
  end package;
end entity;
architecture a of e is
  use work.e.c;
  use e.all;
  use e.c.k;
  use e.nope.k;
  use e.inner.nope;
  use a.later.k;
  package later is
    constant k : integer := 3;
  end package;
begin
  b : block is
    package local is
      constant k : integer := 4;
    end package;
  begin
  end block;
  b2 : block is
    use b.local.k;
  begin
  end block;
end architecture;
