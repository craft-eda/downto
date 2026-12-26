-- An interface package inside the package it names is an error (LRM 4.9,
-- 6.5.5) and denotes no instance. Generics that lead to it have no value, and
-- elaboration ends: in the generic lists of a design entity, a component and
-- a block, named through an alias, with actuals that are their own, and in a
-- process.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: s1: work.sub(a)
-- CHECK-NEXT: generic r : ?
-- CHECK-NEXT: generic s : ?
-- CHECK-NEXT: generic u : ?
-- CHECK-NEXT: constant k : ?
-- CHECK-NEXT: s2: work.sub(a) [component sub]
-- CHECK-NEXT: generic r : ?
-- CHECK-NEXT: generic s : ?
-- CHECK-NEXT: generic u : ?
-- CHECK-NEXT: constant k : ?
-- CHECK-NEXT: b: block
-- CHECK-NEXT: generic r : ?
-- CHECK-NEXT: constant q : ?
-- CHECK-NEXT: p: process
-- CHECK: error[DT0218]: an interface package inside package h names that package
-- CHECK-NEXT: error[DT0213]: i is used before its declaration
-- CHECK-NEXT: error[DT0351]: generic q has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: error[DT0218]: an interface package inside package h names that package
-- CHECK-NEXT: error[DT0213]: i is used before its declaration
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package n is
  package h is
    generic (package ip is new h generic map (<>));
    constant c : integer := ip.c;
  end package;
  alias hh is h;
  package g is
    generic (package q is new hh generic map (<>));
    constant c : integer := q.c;
  end package;
end package;
entity sub is
  generic (package r is new work.n.g generic map (<>);
           package s is new work.n.h generic map (<>);
           package u is new work.n.h generic map (ip => s));
end entity;
architecture a of sub is
  constant k : integer := r.c + s.c + u.c;
begin
end architecture;
entity top is end entity;
architecture x of top is
  package i is new work.n.h generic map (ip => i);
  package j is new work.n.h generic map (ip => i);
  package k is new work.n.g generic map (q => j);
  package l is new work.n.g;
  component sub is
    generic (package r is new work.n.g generic map (<>);
             package s is new work.n.h generic map (<>);
             package u is new work.n.h generic map (ip => s));
  end component;
begin
  s1 : entity work.sub generic map (k, i, j);
  s2 : component sub generic map (l, i, j);
  b : block is
    generic (package r is new work.n.h generic map (<>));
    generic map (r => j);
    constant q : integer := r.c;
  begin
  end block;
  p : process
    package h is
      generic (package ip is new h generic map (<>));
      constant c : integer := ip.c;
      procedure p;
    end package;
    package body h is
      procedure p is
      begin
        ip.p;
      end procedure;
    end package body;
    package i is new h generic map (ip => i);
    variable v : integer := i.c;
  begin
    i.p;
    wait;
  end process;
end architecture;
