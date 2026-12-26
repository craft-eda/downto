-- The uninstantiated package name of a package instantiation or of an
-- interface package denotes a package declared by a package declaration
-- (LRM 4.9, 6.5.5), at every level of nesting: a name that denotes nothing
-- is an error at the name, once, and what the instance would declare is not
-- reported again. A library unit's own name is reported by the unit index.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:122..130: error[DT0202]: missing1 is not declared in library work
-- CHECK: p.vhd:178..186: error[DT0202]: missing2 is not declared in library work
-- CHECK: p.vhd:208..216: error[DT0206]: missing3 is not declared
-- CHECK: p.vhd:261..269: error[DT0215]: missing4 is declared in an uninstantiated package, which makes nothing visible outside itself (LRM 4.7)
-- CHECK: p.vhd:291..296: error[DT0206]: nolib is not declared
-- CHECK: p.vhd:442..450: error[DT0202]: missing6 is not declared in library work
-- CHECK: p.vhd:617..625: error[DT0202]: missing7 is not declared in library work
-- CHECK: p.vhd:705..713: error[DT0202]: missing8 is not declared in library work
-- CHECK: p.vhd:811..819: error[DT0202]: no design unit work.missing9
-- CHECK-NOT: error
-- FILE: p.vhd
package g is
  generic (n : integer);
  constant c : integer := n;
end package;
package outer is
  package p1 is new work.missing1 generic map (n => 1);
  package p2 is new work.missing2;
  package p3 is new missing3 generic map (1);
  package p4 is new work.g.missing4;
  package p5 is new nolib.g;
  constant k : integer := p1.c;
  package good is new work.g generic map (n => 1);
end package;
entity e is
  generic (package p6 is new work.missing6 generic map (<>);
           package fine is new work.g generic map (<>));
end entity;
architecture a of e is
  component comp is
    generic (package p7 is new work.missing7 generic map (<>));
  end component;
begin
  process
    package p8 is new work.missing8 generic map (n => 1);
  begin
    wait;
  end process;
end architecture;
package top is new work.missing9 generic map (n => 1);
