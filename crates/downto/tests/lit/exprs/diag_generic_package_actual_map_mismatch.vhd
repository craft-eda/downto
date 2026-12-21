-- The actual of an interface package with a generic map must be an
-- instance whose generic map matches it (LRM 6.5.7.2 a): gr has t =>
-- real where p asks for integer, hc has q => gr where r asks for gi,
-- and hd has e => boolean where r asks for bit. NVC 1.23.1 accepts all
-- three; GHDL 6.1.0 does not support explicit interface package maps.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 742..749 work.gr : error
-- CHECK-NEXT: 830..837 work.hc : error
-- CHECK-NEXT: 904..911 work.hd : error
-- CHECK-NEXT: t.vhd:742..749: error[DT0350]: the actual of generic t in gr does not match the generic map of generic p (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:830..837: error[DT0350]: the actual of generic q in hc does not match the generic map of generic r (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:904..911: error[DT0350]: the actual of generic e in hd does not match the generic map of generic r (LRM 6.5.7.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (type t);
end package;
package hp is
  generic (type e; package q is new work.gp generic map (<>));
end package;
package gi is new work.gp generic map (t => integer);
package gr is new work.gp generic map (t => real);
package user is
  generic (
    package p is new work.gp generic map (t => integer);
    package r is new work.hp generic map (e => bit, q => work.gi)
  );
end package;
package hb is new work.hp generic map (e => bit, q => work.gi);
package hc is new work.hp generic map (e => bit, q => work.gr);
package hd is new work.hp generic map (e => boolean, q => work.gi);
package u is
  package ok is new work.user generic map (p => work.gi, r => work.hb);
  package bad1 is new work.user generic map (p => work.gr, r => work.hb);
  package bad2 is new work.user generic map (p => work.gi, r => work.hc);
  package bad3 is new work.user generic map (p => work.gi, r => work.hd);
end package;
