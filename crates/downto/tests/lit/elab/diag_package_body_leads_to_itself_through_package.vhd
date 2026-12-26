-- The body of m declares an instance of the m of an instance of h, so the
-- instances have no end (LRM 4.9), also where the way back is through an
-- instance of n, which is an error: n is a package, not an uninstantiated one
-- (LRM 4.7).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: constant a : ?
-- CHECK: warning[DT0470]: d is not known: ip is an instance of m declared in an instance of m, so the instances have no end (LRM 4.9)
-- CHECK: error[DT0354]: n is not an uninstantiated package
-- CHECK: error[DT0219]: ip is not a formal of package n
-- FILE: t.vhd
package h is
  generic (k : integer);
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
      package ip is new work.h1.m generic map (j => 1);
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
begin
end architecture;
