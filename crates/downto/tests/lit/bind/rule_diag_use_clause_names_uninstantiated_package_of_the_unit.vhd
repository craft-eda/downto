-- The prefix of a selected name in a use clause shall not denote an
-- uninstantiated package (LRM 12.4). That holds in the design unit that
-- declares the package, through each construct around the clause, and in the
-- package and its body.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: e.vhd:159..160: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NEXT: e.vhd:207..208: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NEXT: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NEXT: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NEXT: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NEXT: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NEXT: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  package g is
    generic (n : integer);
    constant k : integer := n;
    function f return integer;
    use g.k;
  end package;
  package body g is
    use g.k;
    function f return integer is
    begin
      return k;
    end function;
  end package body;
  package i is new g generic map (n => 1);
  use g.k;
  use a.g.all;
  use work.e.g.k;
  use a.i.f;
begin
  b : block is
    package g is
      generic (n : integer);
      constant k : integer := n;
    end package;
    use b.g.k;
  begin
  end block;
  gen : for j in 0 to 1 generate
    package g is
      generic (n : integer);
      constant k : integer := n;
    end package;
    use gen.g.all;
  begin
  end generate;
end architecture;
