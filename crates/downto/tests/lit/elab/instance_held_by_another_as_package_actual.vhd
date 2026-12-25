-- An instance declared in another, or in an instance declared there, is the
-- actual of a generic package of a package and of a design entity, from the
-- libraries and with values that wait for k = 3 (LRM 6.5.5, 14.4.2.9): c is 2
-- * n or n + 100, d = c + 1 and u = c + d.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic k : natural = 3
-- CHECK-NEXT:   constant v1 : natural = 21
-- CHECK-NEXT:   constant v2 : natural = 211
-- CHECK-NEXT:   constant v3 : natural = 13
-- CHECK-NEXT:   constant v4 : natural = 207
-- CHECK-NEXT:   s1: work.sub(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     constant r1 : natural = 10
-- CHECK-NEXT:     constant r2 : natural = 11
-- CHECK-NEXT:     constant r3 : natural = 21
-- CHECK-NEXT:   s2: work.sub(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     constant r1 : natural = 105
-- CHECK-NEXT:     constant r2 : natural = 106
-- CHECK-NEXT:     constant r3 : natural = 211
-- CHECK-NEXT:   s3: work.sub(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     constant r1 : natural = 6
-- CHECK-NEXT:     constant r2 : natural = 7
-- CHECK-NEXT:     constant r3 : natural = 13
-- CHECK-NEXT:   s4: work.sub(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     constant r1 : natural = 103
-- CHECK-NEXT:     constant r2 : natural = 104
-- CHECK-NEXT:     constant r3 : natural = 207
-- CHECK-NEXT:   s5: work.outer(a)
-- CHECK-NEXT:     generic w : ?
-- CHECK-NEXT:     constant x : natural = 211
-- CHECK-NEXT:     o1: work.sub(a)
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       constant r1 : natural = 10
-- CHECK-NEXT:       constant r2 : natural = 11
-- CHECK-NEXT:       constant r3 : natural = 21
-- CHECK-NEXT:     o2: work.sub(a)
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       constant r1 : natural = 105
-- CHECK-NEXT:       constant r2 : natural = 106
-- CHECK-NEXT:       constant r3 : natural = 211
-- CHECK-NEXT:   s6: work.outer(a)
-- CHECK-NEXT:     generic w : ?
-- CHECK-NEXT:     constant x : natural = 207
-- CHECK-NEXT:     o1: work.sub(a)
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       constant r1 : natural = 6
-- CHECK-NEXT:       constant r2 : natural = 7
-- CHECK-NEXT:       constant r3 : natural = 13
-- CHECK-NEXT:     o2: work.sub(a)
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       constant r1 : natural = 103
-- CHECK-NEXT:       constant r2 : natural = 104
-- CHECK-NEXT:       constant r3 : natural = 207
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package h is
  generic (n : natural);
  constant c : natural := n;
  constant d : natural;
end package;
package body h is
  constant d : natural := c + 1;
end package body;
package g is
  generic (n : natural);
  package i is new work.h generic map (n => n * 2);
  package nest is
    generic (z : natural);
    package ii is new work.h generic map (n => n + z);
  end package;
  package ne is new nest generic map (z => 100);
end package;
package lib is new work.g generic map (n => 5);
package user is
  generic (package p is new work.h generic map (<>));
  constant u : natural := p.c + p.d;
end package;
package lu is new work.user generic map (p => work.lib.i);
package lv is new work.user generic map (p => work.lib.ne.ii);
entity sub is generic (package q is new work.h generic map (<>)); end entity;
architecture a of sub is
  constant r1 : natural := q.c;
  constant r2 : natural := q.d;
  package u is new work.user generic map (p => q);
  constant r3 : natural := u.u;
begin end architecture;
entity outer is generic (package w is new work.g generic map (<>)); end entity;
architecture a of outer is
  package ow is new work.user generic map (p => w.ne.ii);
  constant x : natural := ow.u;
begin
  o1 : entity work.sub generic map (q => w.i);
  o2 : entity work.sub generic map (q => w.ne.ii);
end architecture;
entity top is generic (k : natural := 3); end entity;
architecture a of top is
  package l is new work.g generic map (n => k);
  package tu is new work.user generic map (p => l.i);
  package tv is new work.user generic map (p => l.ne.ii);
  constant v1 : natural := work.lu.u;
  constant v2 : natural := work.lv.u;
  constant v3 : natural := tu.u;
  constant v4 : natural := tv.u;
begin
  s1 : entity work.sub generic map (q => work.lib.i);
  s2 : entity work.sub generic map (q => work.lib.ne.ii);
  s3 : entity work.sub generic map (q => l.i);
  s4 : entity work.sub generic map (q => l.ne.ii);
  s5 : entity work.outer generic map (w => work.lib);
  s6 : entity work.outer generic map (w => l);
end architecture;
