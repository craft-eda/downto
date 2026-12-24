-- By default a name of a deferred constant in the default of a formal
-- generic before its full declaration is accepted, as NVC 1.23.1 and GHDL
-- 6.1.0 accept it; under --strict it is DT0915 (LRM 4.8).
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant b : integer;
  package n is
    generic (g : integer := b);
  end package n;
  procedure q generic (h : integer := b) parameter (x : integer := b);
end package;
package body p is
  constant b : integer := 4;
  procedure q generic (h : integer := b) parameter (x : integer := b) is
  begin
  end procedure;
end package body;
