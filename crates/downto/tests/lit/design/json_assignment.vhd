-- The JSON of a process with its statements and expressions (DS-1, DS-8,
-- DS-9).
-- RUN: downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-design","version":3,
-- CHECK-SAME: "instances":[],"children":[],"processes":[{"label":"p","region":0,"origin":"assignment","postponed":false,"sensitivity":{"inferred":[0,1]},"locals":[],"body":[1],"span":[1,111,112]}],"subprograms":null,
-- CHECK-SAME: "exprs":[{"type":0,"kind":{"object":0},"span":[1,124,125]},{"type":1,"kind":{"object":1},"span":[1,142,143]},{"type":0,"kind":{"object":2},"span":[1,115,116]},{"type":1,"kind":{"object":1},"span":[1,142,143]},{"type":0,"kind":{"object":0},"span":[1,124,125]},{"type":2,"kind":{"call":{"callee":{"operation":{"unary":"not"}},"object":null,"arguments":[4]}},"span":[1,120,125]},{"type":3,"kind":{"value":1000000},"span":[1,132,136]}],
-- CHECK-SAME: "stmts":[{"label":null,"kind":{"signal_assign":{"target":2,"delay":{"inertial":{"reject":null}},"waveform":[{"value":5,"after":6}]}},"span":[1,111,112]},{"label":null,"kind":{"if":{"branches":[{"condition":3,"body":[0]}],"otherwise":[]}},"span":[1,111,112]}],"attributes":null,"pending":["processes","subprograms","attributes"]}]}
-- FILE: t.vhd
entity top is
  port (a : in bit; s : in boolean; q : out bit);
end entity;
architecture rtl of top is
begin
  p : q <= not a after 1 ns when s;
end architecture;
