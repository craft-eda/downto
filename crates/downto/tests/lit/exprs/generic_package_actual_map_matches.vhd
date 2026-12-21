-- The generic map of interface package p is read with v replaced by
-- its actual, so gi matches it (LRM 6.5.7.2 a); s takes any instance
-- of gp (6.5.7.2 b). NVC 1.23.1 requires the body of user before an
-- instantiation; GHDL 6.1.0 does not support explicit interface package
-- maps.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t);
end package;
package gi is new work.gp generic map (t => integer);
package gn is new work.gp generic map (t => natural);
package user is
  generic (
    type v;
    package p is new work.gp generic map (t => v);
    package s is new work.gp generic map (<>)
  );
end package;
package u is
  package a is new work.user generic map (v => integer, p => work.gi, s => work.gi);
  package b is new work.user generic map (v => integer, p => work.gi, s => work.gn);
end package;
