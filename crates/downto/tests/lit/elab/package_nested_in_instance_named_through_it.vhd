-- The package h of the instance i sees the declarations of i, and that of j
-- those of j: an alias of a constant or a type, and the literals that the
-- alias of a type declares with it (LRM 4.9, 6.6.1, 6.6.3). k = 10 and 20.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant r1 : natural = 10
-- CHECK-NEXT:   constant r2 : natural = 13
-- CHECK-NEXT:   constant r3 : natural = 20
-- CHECK-NEXT:   constant r4 : natural = 24
-- CHECK-NEXT:   constant r5 : natural = 20
-- CHECK-NEXT:   signal s1 : t
-- CHECK-NEXT:   signal s2 : t
-- CHECK-NEXT:   signal s3 : t
-- CHECK-NEXT:   signal s4 : t
-- CHECK-NEXT:   signal s5 : t
-- CHECK-NEXT:   signal s6 : t
-- CHECK-NEXT:   _p0: assignment
-- CHECK-NEXT:     sensitivity s2
-- CHECK-NEXT:     drives s1
-- CHECK-NEXT:   _p1: assignment
-- CHECK-NEXT:     sensitivity s4
-- CHECK-NEXT:     drives s3
-- CHECK-NEXT: t.vhd:848..858: error[DT0302]: expression of type t where type i.t is required
-- CHECK-NEXT: t.vhd:45..46: note: required type declared here
-- CHECK-NEXT: t.vhd:295..296: note: required type is a type of this package instance
-- CHECK-NEXT: t.vhd:886..896: error[DT0302]: expression of type t where type j.t is required
-- CHECK-NEXT: t.vhd:45..46: note: required type declared here
-- CHECK-NEXT: t.vhd:341..342: note: required type is a type of this package instance
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  generic (n : natural);
  type t is (lo, hi);
  constant k : natural := n * 10;
  package h is
    generic (m : natural);
    alias al is k;
    alias at is t;
    constant v : natural := al + m;
  end package;
  package c is
    alias ac is k;
  end package;
end package;
package i is new work.p generic map (n => 1);
package j is new work.p generic map (n => 2);
package qi is new work.i.h generic map (m => 3);
package qj is new work.j.h generic map (m => 4);
entity top is end entity;
architecture a of top is
  constant r1 : natural := work.qi.al;
  constant r2 : natural := work.qi.v;
  constant r3 : natural := work.qj.al;
  constant r4 : natural := work.qj.v;
  constant r5 : natural := work.j.c.ac;
  signal s1 : work.i.t;
  signal s2 : work.qi.at;
  signal s3 : work.j.t;
  signal s4 : work.qj.at;
  signal s5 : work.i.t := work.qi.lo;
  signal s6 : work.j.t := work.qj.hi;
begin
  s1 <= s2;
  s3 <= s4;
end architecture;
