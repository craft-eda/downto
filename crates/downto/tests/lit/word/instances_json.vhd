-- The member `anonymous` of a unit has the signals of its actuals, each with the
-- association, the object and the items of its assignment. Their numbers follow
-- those of the design unit, and no other table names them (WS-11, WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,"design":{"format":"downto-design","version":6}
-- CHECK-SAME: "processes":[{"outcome":{"items":[0]},"assertions":[],"early":[]}],"refusals":[],"pending":[]}
-- CHECK-SAME: "pending":["attributes"]},"types":[],"states":[],"exprs":[
-- CHECK-SAME: {"type":1,"kind":{"design":{"call":{"callee":{"operation":{"binary":"and"}},"object":null,"arguments":[1,2]}}},"span":[1,265,272],"call":null}]
-- CHECK-SAME: ,"items":[{"process":0,"target":{"of":{"object":3},"part":[]},"type":0,"kind":{"assign":{"data":0}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: [1,224,231]]}]
-- CHECK-SAME: ,"signals":[{"signal":{"object":2},"sources":[{"instance":{"instance":0,"connection":1}}],"forced":{"driving":false,"effective":false},"resolution":"unresolved"},{"signal":{"object":3},"sources":[{"item":0}],"forced":{"driving":false,"effective":false},"resolution":"unresolved"}]
-- CHECK-SAME: ,"processes":[{"outcome":{"items":[0]},"assertions":[],"early":[]}],"anonymous":[{"of":{"instance":{"instance":0,"connection":0}},"object":{"name":"<l.i>","kind":{"signal":{"resolution":"unresolved","guarded":null}},"type":1,"init":null,"region":0,"package":null,"span":[1,265,272]}
-- CHECK-SAME: ,"outcome":{"items":[{"process":1,"target":{"of":{"object":4},"part":[]},"type":1,"kind":{"assign":{"data":3}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: [1,265,272]]}]}}],"refusals":[],"pending":[]}]}
-- FILE: t.vhd
entity leaf is
  port (i : in bit; o : out bit);
end entity;
architecture rtl of leaf is
begin
  o <= i;
end architecture;
entity top is
  port (a, b : in bit; x, y : out bit);
end entity;
architecture rtl of top is
begin
  y <= b;
  l : entity work.leaf port map (a and b, x);
end architecture;
