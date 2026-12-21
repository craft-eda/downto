-- Inside outer, pv has t => v, whose actual is not known until outer is
-- instantiated, so its match with the map of p is not decided here
-- (LRM 6.5.7.2 a). NVC 1.23.1 accepts it; GHDL 6.1.0 does not support
-- explicit interface package maps.
-- RUN: downto exprs --unit work.outer t.vhd | FileCheck %s
-- CHECK: work.outer package t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t);
end package;
package ua is
  generic (package p is new work.gp generic map (t => integer));
end package;
package outer is
  generic (type v);
  package pv is new work.gp generic map (t => v);
  package u is new work.ua generic map (p => pv);
end package;
