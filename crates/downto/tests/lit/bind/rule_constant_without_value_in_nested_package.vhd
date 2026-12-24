-- A package declaration may hold a deferred constant wherever it stands
-- (LRM 6.4.2.2): in an architecture, a package, a package body or a
-- subprogram.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant c0 : integer;
  package n is
    constant c1 : integer;
  end package n;
end package;
package body p is
  constant c0 : integer := 0;
  package body n is
    constant c1 : integer := 1;
  end package body n;
  package m is
    constant c2 : integer;
  end package m;
  package body m is
    constant c2 : integer := 2;
  end package body m;
end package body;
entity e is
end entity;
architecture a of e is
  package n is
    constant c3 : integer;
  end package n;
  package body n is
    constant c3 : integer := 3;
  end package body n;
  function f return integer is
    package n is
      constant c4 : integer;
    end package n;
    package body n is
      constant c4 : integer := 4;
    end package body n;
  begin
    return n.c4;
  end function;
begin
end architecture;
