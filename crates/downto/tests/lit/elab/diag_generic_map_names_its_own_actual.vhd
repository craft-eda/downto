-- The generic map of j names the actual of q in j itself, by way of i, an
-- instance of g in g, which is an error (LRM 4.9): in every other text a map
-- names what is visible before it (LRM 12.3), and never itself. The actual is
-- not known.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT: s: work.sub(a)
-- CHECK-NEXT: generic a : ?
-- CHECK-NEXT: t.vhd:270..271: error[DT0218]: package g is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:315..316: error[DT0218]: package g is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:335..342: error[DT0350]: n is not a package instance (LRM 6.5.7.2)
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  package h is
    generic (z : integer := 1);
    package n is
      generic (y : integer := 1);
    end package;
  end package;
  package w is new h;
  package g is
    generic (k : integer := 1; package q is new h generic map (<>));
    package i is new g generic map (q => q);
    package j is new g generic map (q => i.j.q.n);
  end package;
  package gg is new g generic map (q => w);
end package;
entity sub is
  generic (package a is new work.p.g generic map (<>));
end entity;
architecture a of sub is
begin
end architecture;
entity top is end entity;
architecture x of top is
begin
  s : entity work.sub generic map (work.p.gg.j);
end architecture;
