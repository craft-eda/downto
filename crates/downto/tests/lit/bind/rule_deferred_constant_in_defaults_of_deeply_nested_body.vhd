-- The default of a subprogram parameter may name a deferred constant before
-- its full declaration (LRM 4.8). A package body two levels inside a library
-- package body sees its package's declarations, as each body continues the
-- declarative region of its package (LRM 12.1), so z is the deferred
-- constant of n, not the constant declared later in the body.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  package o is
    package n is
      constant z : integer;
      function q (x : integer := z) return integer;
    end package n;
  end package o;
end package p;
package body p is
  package body o is
    package body n is
      function q (x : integer := z) return integer is
      begin
        return x;
      end function;
      function r (x : integer := z) return integer is
      begin
        return x;
      end function;
      constant z : integer := 1;
      constant y : integer := r;
    end package body n;
  end package body o;
end package body p;
