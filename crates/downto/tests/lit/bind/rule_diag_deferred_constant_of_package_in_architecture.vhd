-- A package declared in an architecture, with its body: the function names
-- the deferred constant before its full declaration (LRM 4.8). The constant
-- is declared by the design unit that holds the use, not by the package of a
-- library package body.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:218..219: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  package n is
    constant b : integer;
    function g return integer;
  end package n;
  package body n is
    function g return integer is
    begin
      return b;
    end function;
    constant b : integer := 1;
  end package body n;
begin
end architecture;
