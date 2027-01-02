-- The JSON form has the design unit whole and the tables of the words, by the
-- rule of the design. Each signal has its sources and how it is resolved
-- (WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,"design":{"format":"downto-design","version":6}
-- CHECK-SAME: "attributes":null,"pending":["attributes"]},"types":[],"states":[]
-- CHECK-SAME: ,"exprs":[{"type":0,"kind":{"design":{"object":2}},"span":[1,193,194],"call":null},{"type":3,"kind":{"design":{"value":1}},"span":[1,197,200],"call":null},{"type":4,"kind":{"design":{"call":{"callee":{"operation":{"binary":"eq"}},"object":null,"arguments":[0,1]}}},"span":[1,193,200],"call":null},{"type":0,"kind":{"design":{"object":0}},"span":[1,186,187],"call":null},{"type":0,"kind":{"design":{"object":1}},"span":[1,206,207],"call":null},{"type":0,"kind":{"select":{"arms":[{"condition":2,"value":3}],"otherwise":4}},"span":[1,181,208],"call":null},{"type":2,"kind":{"design":{"object":3}},"span":[1,216,217],"call":null},{"type":0,"kind":{"design":{"object":0}},"span":[1,240,241],"call":null},{"type":0,"kind":{"design":{"object":1}},"span":[1,264,265],"call":null},{"type":0,"kind":{"case":{"matching":false,"selector":6,"alternatives":[{"choices":[{"value":{"array":{"ranges":[
-- CHECK-SAME: [0,"to",1]],"elements":[0,0]}}}],"value":7},{"choices":["others"],"value":8}]}},"span":[1,211,289],"call":null}]
-- CHECK-SAME: ,"items":[{"process":0,"target":{"of":{"object":4},"part":[]},"type":0,"kind":{"assign":{"data":5}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: [1,181,208]]},{"process":1,"target":{"of":{"object":5},"part":[]},"type":0,"kind":{"assign":{"data":9}},"start":"run","delay":{"after":1,"mechanism":"transport"},"settled":false,"spans":[
-- CHECK-SAME: [1,211,289]]}]
-- CHECK-SAME: ,"signals":[{"signal":{"object":4},"sources":[{"item":0}],"forced":{"driving":false,"effective":false},"resolution":"unresolved"},{"signal":{"object":5},"sources":[{"item":1}],"forced":{"driving":false,"effective":false},"resolution":"unresolved"},{"signal":{"object":6},"sources":[{"process":2}],"forced":{"driving":false,"effective":false},"resolution":"unresolved"}],"processes":[{"outcome":{"items":[0]},"assertions":[],"early":[]},{"outcome":{"items":[1]},"assertions":[],"early":[]},{"outcome":{"refused":0},"assertions":[],"early":[]}]
-- CHECK-SAME: ,"refusals":[{"of":{"process":2},"reason":"delay","span":[1,311,312],"message":"the waveform has 2 elements","unknown":null,"drivers":[{"of":{"object":6},"part":[]}]}],"pending":[]}]}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in bit; v : in bit_vector(1 downto 0); x, y, z : out bit);
end entity;
architecture rtl of top is
begin
  x <= a when c = '1' else b;
  with v select y <= transport a after 1 fs when "00", b after 1 fs when others;
  z <= a after 1 ns, b after 2 ns;
end architecture;
