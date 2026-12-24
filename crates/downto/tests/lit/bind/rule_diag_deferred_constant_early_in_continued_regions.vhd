-- In a package body two levels inside a library package body, and in the
-- architecture's body of a package the entity declares, a name of the
-- package's deferred constant outside an admitted default is an error up to
-- the end of its full declaration (LRM 4.8, 12.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:279..280: error[DT0222]: deferred constant z is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: t.vhd:589..590: error[DT0222]: deferred constant w is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  package o is
    package n is
      constant z : integer;
      function q return integer;
    end package n;
  end package o;
end package p;
package body p is
  package body o is
    package body n is
      function q return integer is
      begin
        return z;
      end function;
      constant z : integer := 1;
      constant y : integer := z;
    end package body n;
  end package body o;
end package body p;
entity e is
  package n is
    constant w : integer;
  end package n;
end entity e;
architecture a of e is
  package body n is
    constant v : integer := w;
    constant w : integer := 1;
    constant u : integer := w;
  end package body n;
begin
end architecture a;
