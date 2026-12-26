-- A call through a package instance passed to another design entity or block
-- runs where the instance is declared, and so do the external names it reads
-- (LRM 6.5.6.2, 14.3.3.4). An absolute pathname starts at the root of the
-- hierarchy and a package pathname at a library; a relative one starts at the
-- concurrent region the name is written in, not at the one that calls
-- (LRM 8.7). The constants named like those of the declaring blocks in LEAF
-- and INNER show a name read from the wrong region.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: r(1): for generate
-- CHECK: u_absolute: work.leaf(a)
-- CHECK: constant c1 : integer = 13
-- CHECK: constant c3 : integer = 15
-- CHECK: constant c2 : integer = 14
-- CHECK: u_package: work.leaf(a)
-- CHECK: constant c1 : integer = 101
-- CHECK: constant c3 : integer = 103
-- CHECK: constant c2 : integer = 102
-- CHECK: u_index: work.leaf(a)
-- CHECK: constant c1 : integer = 11
-- CHECK: constant c3 : integer = 13
-- CHECK: constant c2 : integer = 12
-- CHECK: u_here: work.leaf(a)
-- CHECK: constant c1 : integer = 8
-- CHECK: constant c3 : integer = 10
-- CHECK: constant c2 : integer = 9
-- CHECK: u_up: work.leaf(a)
-- CHECK: constant c1 : integer = 1011
-- CHECK: constant c3 : integer = 1013
-- CHECK: constant c2 : integer = 1012
-- CHECK: u_beside: work.leaf(a)
-- CHECK: constant c1 : integer = 25
-- CHECK: constant c3 : integer = 27
-- CHECK: constant c2 : integer = 26
-- CHECK: u_alias: work.leaf(a)
-- CHECK: constant c1 : integer = 13
-- CHECK: constant c3 : integer = 15
-- CHECK: constant c2 : integer = 14
-- CHECK: bb: block
-- CHECK: constant c1 : integer = 8
-- CHECK: r(2): for generate
-- CHECK: u_absolute: work.leaf(a)
-- CHECK: constant c1 : integer = 13
-- CHECK: constant c3 : integer = 15
-- CHECK: constant c2 : integer = 14
-- CHECK: u_package: work.leaf(a)
-- CHECK: constant c1 : integer = 101
-- CHECK: constant c3 : integer = 103
-- CHECK: constant c2 : integer = 102
-- CHECK: u_index: work.leaf(a)
-- CHECK: constant c1 : integer = 21
-- CHECK: constant c3 : integer = 23
-- CHECK: constant c2 : integer = 22
-- CHECK: u_here: work.leaf(a)
-- CHECK: constant c1 : integer = 15
-- CHECK: constant c3 : integer = 17
-- CHECK: constant c2 : integer = 16
-- CHECK: u_up: work.leaf(a)
-- CHECK: constant c1 : integer = 1021
-- CHECK: constant c3 : integer = 1023
-- CHECK: constant c2 : integer = 1022
-- CHECK: u_beside: work.leaf(a)
-- CHECK: constant c1 : integer = 49
-- CHECK: constant c3 : integer = 51
-- CHECK: constant c2 : integer = 50
-- CHECK: u_alias: work.leaf(a)
-- CHECK: constant c1 : integer = 13
-- CHECK: constant c3 : integer = 15
-- CHECK: constant c2 : integer = 14
-- CHECK: bb: block
-- CHECK: constant c1 : integer = 15
-- CHECK-NOT: DT0
-- FILE: t.vhd
package gp is
  constant gk : integer := 100;
end package;
package h is
  generic (impure function fn (x : integer) return integer);
  impure function g (x : integer) return integer;
end package;
package body h is
  impure function g (x : integer) return integer is
  begin
    return fn(x);
  end function;
end package body;
entity inner is
  generic (package p is new work.h generic map (<>));
end entity;
architecture a of inner is
  constant bc : integer := 9000;
  constant rc : integer := 9000;
  constant c2 : integer := p.g(2);
begin
end architecture;
entity leaf is
  generic (package p is new work.h generic map (<>));
end entity;
architecture a of leaf is
  constant bc : integer := 5000;
  constant rc : integer := 5000;
  constant c1 : integer := p.g(1);
begin
  b : block
    constant bc : integer := 7000;
    constant c3 : integer := p.g(3);
  begin
  end block;
  i : entity work.inner generic map (p => p);
end architecture;
entity k is
  generic (n : integer);
end entity;
architecture a of k is
  constant kc : integer := 12 * n;
begin
end architecture;
entity top is
end entity;
architecture a of top is
  constant tc : integer := 1000;
begin
  k0 : entity work.k generic map (n => 1);
  r : for i in 1 to 2 generate
    constant rc : integer := 10 * i;
  begin
    k1 : entity work.k generic map (n => 2 * i);
    b : block
      constant bc : integer := 7 * i;
      alias ab is << constant .top.k0.kc : integer >>;
      impure function f_absolute (x : integer) return integer is
      begin
        return x + << constant .top.k0.kc : integer >>;
      end function;
      impure function f_package (x : integer) return integer is
      begin
        return x + << constant @work.gp.gk : integer >>;
      end function;
      impure function f_index (x : integer) return integer is
      begin
        return x + << constant .top.r(i).rc : integer >>;
      end function;
      impure function f_here (x : integer) return integer is
      begin
        return x + << constant bc : integer >>;
      end function;
      impure function f_up (x : integer) return integer is
      begin
        return x + << constant ^.rc : integer >> + << constant ^.^.tc : integer >>;
      end function;
      impure function f_beside (x : integer) return integer is
      begin
        return x + << constant ^.k1.kc : integer >>;
      end function;
      impure function f_alias (x : integer) return integer is
      begin
        return x + ab;
      end function;
      package l_absolute is new work.h generic map (fn => f_absolute);
      package l_package is new work.h generic map (fn => f_package);
      package l_index is new work.h generic map (fn => f_index);
      package l_here is new work.h generic map (fn => f_here);
      package l_up is new work.h generic map (fn => f_up);
      package l_beside is new work.h generic map (fn => f_beside);
      package l_alias is new work.h generic map (fn => f_alias);
    begin
      u_absolute : entity work.leaf generic map (p => l_absolute);
      u_package : entity work.leaf generic map (p => l_package);
      u_index : entity work.leaf generic map (p => l_index);
      u_here : entity work.leaf generic map (p => l_here);
      u_up : entity work.leaf generic map (p => l_up);
      u_beside : entity work.leaf generic map (p => l_beside);
      u_alias : entity work.leaf generic map (p => l_alias);
      bb : block
        generic (package p is new work.h generic map (<>));
        generic map (p => l_here);
        constant bc : integer := 6000;
        constant c1 : integer := p.g(1);
      begin
      end block;
    end block;
  end generate;
end architecture;
