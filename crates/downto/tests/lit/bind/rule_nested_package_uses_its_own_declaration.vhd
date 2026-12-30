-- Inside a nested package its name denotes the package, and what it declared
-- before is visible by selection (LRM 12.3 f), so a use clause may name it
-- (LRM 12.4). It adds nothing. A name that the package has not declared
-- before the clause is an error.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0214]: z is not declared in package i
-- CHECK-NEXT: error[DT0214]: nope is not declared in package i
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  package i is
    constant k : integer := 1;
    use i.k;
    use i.all;
    constant y : integer := k;
    use i.z;
    constant z : integer := k;
    use i.nope;
  end package;
end package;
entity e is
  package i is
    constant k : integer := 1;
    use e.i.k;
    use work.e.i.all;
    constant z : integer := k;
  end package;
end entity;
