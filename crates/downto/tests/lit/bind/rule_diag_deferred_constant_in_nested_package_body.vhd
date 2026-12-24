-- A subprogram of a nested package body inside the package body names a
-- deferred constant of the enclosing package before its full declaration
-- (LRM 4.8): the nested body is part of the package body. GHDL 6.1.0
-- rejects the design; NVC 1.23.1 accepts it.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:207..208: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  constant b : integer;
  package n is
    function g return integer;
  end package n;
end package;
package body p is
  package body n is
    function g return integer is
    begin
      return b;
    end function;
  end package body n;
  constant b : integer := 4;
end package body;
