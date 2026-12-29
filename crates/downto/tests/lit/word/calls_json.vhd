-- The JSON form of an expression from the body of a function (WS-14): `span` is its
-- place there and `call` the place of the call. An actual has its own place only.
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: "states":[],"exprs":[{"type":0,"kind":{"design":{"object":0}},"span":[1,192,193],"call":null},{"type":0,"kind":{"design":{"object":1}},"span":[1,195,196],"call":null},{"type":1,"kind":{"design":{"call":{"callee":{"operation":{"unary":"not"}},"object":null,"arguments":[1]}}},"span":[1,154,159],"call":[1,190,197]},{"type":1,"kind":{"design":{"call":{"callee":{"operation":{"binary":"and"}},"object":null,"arguments":[0,2]}}},"span":[1,148,159],"call":[1,190,197]},{"type":1,"kind":{"design":{"call":{"callee":{"operation":{"binary":"xor"}},"object":null,"arguments":[3,0]}}},"span":[1,190,203],"call":null}]
-- CHECK-SAME: ,"items":[{"process":0,"target":{"of":{"object":2},"part":[]},"type":0,"kind":{"assign":{"data":4}},"start":"run","delay":null,"spans":[
-- CHECK-SAME: [1,185,204]]}],"signals":null,"processes":[{"outcome":{"items":[0]},"assertions":[]}],"refusals":[],"pending":["signals"]}]}
-- FILE: t.vhd
entity top is
  port (a, b : in bit; y : out bit);
end entity;
architecture rtl of top is
  function f(x, z : bit) return bit is
  begin
    return x and not z;
  end function;
begin
  y <= f(a, b) xor a;
end architecture;
