-- Inside outer, pq has q => q2, an interface package whose actual is
-- not known until outer is instantiated, so its match with the map of p
-- is not decided here (LRM 6.5.7.2 a). NVC 1.23.1 rejects q2 as an actual
-- and then stops with an internal error; GHDL 6.1.0 also rejects q2.
-- RUN: downto exprs --unit work.outer t.vhd | FileCheck %s
-- CHECK: work.outer package t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t);
end package;
package gq is
  generic (package q is new work.gp generic map (<>));
end package;
package gi is new work.gp generic map (t => integer);
package ub is
  generic (package p is new work.gq generic map (q => work.gi));
end package;
package outer is
  generic (package q2 is new work.gp generic map (<>));
  package pq is new work.gq generic map (q => q2);
  package u is new work.ub generic map (p => pq);
end package;
