-- The JSON form of a process with variables, an `update` and an assertion (WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,"design":{"format":"downto-design","version":5}
-- CHECK-SAME: "attributes":null,"pending":["attributes"]},"types":[],"states":[]
-- CHECK-SAME: ,"exprs":[{"type":4,"kind":{"design":{"value":0}},"span":[1,251,254],"call":null},{"type":0,"kind":{"design":{"object":1}},"span":[1,263,264],"call":null},{"type":4,"kind":{"design":{"value":1}},"span":[1,267,270],"call":null},{"type":5,"kind":{"design":{"call":{"callee":{"operation":{"binary":"eq"}},"object":null,"arguments":[1,2]}}},"span":[1,263,270],"call":null},{"type":0,"kind":{"design":{"object":0}},"span":[1,287,288],"call":null},{"type":0,"kind":{"select":{"arms":[{"condition":3,"value":4}],"otherwise":0}},"span":[1,260,301],"call":null},{"type":3,"kind":{"design":{"value":{"array":{"ranges":[
-- CHECK-SAME: [0,"to",1]],"elements":[0,1]}}}},"span":[1,331,335],"call":null},{"type":1,"kind":{"design":{"object":2}},"span":[1,343,344],"call":null},{"type":3,"kind":{"update":{"base":6,"part":[{"index":[7]}],"value":5}},"span":[1,341,345],"call":null}]
-- CHECK-SAME: ,"items":[{"process":0,"target":{"of":{"object":3},"part":[]},"type":3,"kind":{"assign":{"data":8}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: [1,326,336],[1,341,351]]}]
-- CHECK-SAME: ,"signals":[{"signal":{"object":3},"sources":[{"item":0}],"forced":{"driving":false,"effective":false},"resolution":"unresolved"},{"signal":{"object":4},"sources":[{"process":1}],"forced":{"driving":false,"effective":false},"resolution":"unresolved"}],"processes":[{"outcome":{"items":[0]},"assertions":[
-- CHECK-SAME: [1,306,321]],"early":[]},{"outcome":{"refused":0},"assertions":[],"early":[]}]
-- CHECK-SAME: ,"refusals":[{"of":{"process":1},"reason":"sensitivity","span":[1,392,393],"message":"the process does not wait for c","unknown":null,"drivers":[{"of":{"object":4},"part":[]}]}],"pending":[]}]}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, c : in bit; i : in integer range 0 to 1; x : out bit_vector(0 to 1); y : out bit);
end entity;
architecture rtl of top is
begin
  process (all)
    variable n : bit;
  begin
    n := '0';
    if c = '1' then
      n := a;
    end if;
    assert n = '1';
    x <= "01";
    x(i) <= n;
  end process;
  process (a) begin y <= c; end process;
end architecture;
