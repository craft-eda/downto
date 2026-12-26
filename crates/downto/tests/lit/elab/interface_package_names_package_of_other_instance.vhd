-- An interface package in the body of the package m of h that names the
-- package m of an instance of h names another package than the one around it
-- (LRM 4.9), so it denotes its actual and has the values of that.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: constant a : integer = 15
-- CHECK-NEXT: constant b : integer = 21
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package h is
  generic (k : integer);
  constant c : integer := k;
  package m is
    generic (j : integer);
    constant d : integer := j + k;
    function f return integer;
  end package;
end package;
package h1 is new work.h generic map (k => 10);
package m1 is new work.h1.m generic map (j => 5);
package body h is
  package body m is
    package n is
      generic (package ip is new work.h1.m generic map (<>));
      constant e : integer := ip.d;
    end package;
    package ni is new n generic map (ip => work.m1);
    function f return integer is begin return ni.e; end function;
  end package body;
end package body;
package h2 is new work.h generic map (k => 20);
package m2 is new work.h2.m generic map (j => 1);
entity top is end entity;
architecture x of top is
  constant a : integer := work.m2.f;
  constant b : integer := work.m2.d;
begin
end architecture;
