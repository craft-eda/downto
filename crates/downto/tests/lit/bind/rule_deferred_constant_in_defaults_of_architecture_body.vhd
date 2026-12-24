-- An entity and its architecture form one declarative region (LRM 12.1), so
-- the body of a package declared in the entity can stand in the architecture
-- (LRM 4.8). It sees the declarations of the package: the default of a
-- subprogram parameter there names the deferred constant legally before its
-- full declaration.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  package n is
    constant z : integer;
    function q (x : integer := z) return integer;
  end package n;
end entity e;
architecture a of e is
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
  end package body n;
begin
end architecture a;
