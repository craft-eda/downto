-- The JSON form of an expression from the body of a function (WS-14): `span` is its
-- place there and `call` the place of the call. An actual has its own place only. The
-- assertions of a process are those of its procedures too.
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: "states":[],"exprs":[{"type":0,"kind":{"design":{"object":0}},"span":[1,270,271],"call":null},{"type":0,"kind":{"design":{"object":1}},"span":[1,273,274],"call":null},{"type":1,"kind":{"design":{"call":{"callee":{"operation":{"unary":"not"}},"object":null,"arguments":[1]}}},"span":[1,157,162],"call":[1,268,275]},{"type":1,"kind":{"design":{"call":{"callee":{"operation":{"binary":"and"}},"object":null,"arguments":[0,2]}}},"span":[1,151,162],"call":[1,268,275]},{"type":1,"kind":{"design":{"call":{"callee":{"operation":{"binary":"xor"}},"object":null,"arguments":[3,0]}}},"span":[1,268,281],"call":null},{"type":0,"kind":{"design":{"object":0}},"span":[1,317,318],"call":null}]
-- CHECK-SAME: ,"items":[{"process":0,"target":{"of":{"object":2},"part":[]},"type":0,"kind":{"assign":{"data":4}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: [1,263,282]]},{"process":1,"target":{"of":{"object":3},"part":[]},"type":0,"kind":{"assign":{"data":5}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: [1,339,346]]}],"signals":[{"signal":{"object":2},"sources":[{"item":0}],"forced":{"driving":false,"effective":false},"resolution":"unresolved"},{"signal":{"object":3},"sources":[{"item":1}],"forced":{"driving":false,"effective":false},"resolution":"unresolved"}],"processes":[{"outcome":{"items":[0]},"assertions":[],"early":[]},{"outcome":{"items":[1]},"assertions":[
-- CHECK-SAME: [1,222,237]],"early":[]}],"refusals":[],"pending":[]}]}
-- FILE: t.vhd
entity top is
  port (a, b : in bit; y, z : out bit);
end entity;
architecture rtl of top is
  function f(x, z : bit) return bit is
  begin
    return x and not z;
  end function;
  procedure check(x : bit) is
  begin
    assert x = '1';
  end procedure;
begin
  y <= f(a, b) xor a;
  process (all)
  begin
    check(a);
    check(b);
    z <= a;
  end process;
end architecture;
