-- The JSON marks an item with a settled value, and a process has the variables
-- that it reads before it assigns them (WS-5, WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,
-- CHECK-SAME: "items":[{"process":0,"target":{"of":{"object":1},"part":[]},"type":0,"kind":{"assign":{"data":0}},"start":"run","delay":null,"settled":true,"spans":[
-- CHECK-SAME: [1,143,150]]}]
-- CHECK-SAME: "processes":[{"outcome":{"items":[0]},"assertions":[],"early":[{"variable":2,"read":[1,148,149],"assigned":[1,155,162]}]}]
-- FILE: t.vhd
entity top is
  port (a : in bit; q : out bit);
end entity;
architecture rtl of top is
begin
  process (all)
    variable v : bit;
  begin
    q <= v;
    v := a;
  end process;
end architecture;
