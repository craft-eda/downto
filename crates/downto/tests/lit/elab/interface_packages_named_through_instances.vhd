-- Generic packages named through instances of other packages, at any depth
-- and through generic packages, keep their values (LRM 4.9, 6.5.5): each of
-- them ends before it is named.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: constant c : integer = 304
-- CHECK-NEXT: constant d : integer = 43
-- CHECK-NEXT: s: work.sub(a)
-- CHECK: constant c : integer = 80
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package h is
  generic (k : integer := 1);
  package m is
    generic (j : integer := 2);
    constant c : integer := j + k;
    package deep is
      generic (z : integer := 3);
      constant c : integer := z + j + k;
    end package;
  end package;
  package own is new m generic map (j => k);
  package u is
    generic (package ip is new m generic map (<>); package iq is new own.deep generic map (<>));
    constant c : integer := ip.c + iq.c;
  end package;
  package od is new own.deep;
  package uu is new u generic map (ip => own, iq => od);
end package;
package h1 is new work.h generic map (k => 10);
package o is
  package i is new work.h generic map (k => 100);
  package im is new i.m;
end package;
package user is
  generic (package r is new work.h generic map (<>);
           package r2 is new r.m generic map (<>);
           package r3 is new r2.deep generic map (<>);
           package x is new work.o.i.m generic map (<>);
           package y is new work.o.im.deep generic map (default);
           package z is new work.h1.m generic map (j => 7));
  constant c : integer := r.k + r2.c + r3.c + x.c + y.c + z.c + r.uu.c;
end package;
package h1m is new work.h1.m;
package h1d is new work.h1m.deep;
package od is new work.o.im.deep;
package h1m7 is new work.h1.m generic map (j => 7);
package us is new work.user generic map (work.h1, work.h1m, work.h1d, work.o.im, work.od, work.h1m7);
entity sub is
  generic (package r is new work.h generic map (<>); package r2 is new r.m generic map (<>); package r3 is new r2.deep generic map (<>));
end entity;
architecture a of sub is
  constant c : integer := r.k + r2.c + r3.c + r.uu.c;
begin
end architecture;
entity top is end entity;
architecture x of top is
  constant c : integer := work.us.c;
  constant d : integer := work.h1.uu.c;
begin
  s : entity work.sub generic map (work.h1, work.h1m, work.h1d);
end architecture;
