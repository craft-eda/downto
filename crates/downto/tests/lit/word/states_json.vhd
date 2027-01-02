-- The JSON form of a state, its latch and an item that reads it (WS-8, WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,"design":{"format":"downto-design","version":6}
-- CHECK-SAME: "states":[{"variable":4,"part":[],"type":0,"process":0,"span":[2,229,230]}]
-- CHECK-SAME: {"type":0,"kind":{"state":0},"span":[2,229,230],"call":null}
-- CHECK-SAME: "items":[{"process":0,"target":{"of":{"state":0},"part":[]},"type":0,"kind":{"latch":{"enable":2,"data":3,"initial":{"value":3,"given":true}}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: {"process":0,"target":{"of":{"object":3},"part":[]},"type":0,"kind":{"assign":{"data":7}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, en : in std_logic; q : out std_logic);
end entity;
architecture rtl of top is
begin
  process (all) variable x : std_logic := '1'; begin
    if en = '1' then x := a; end if;
    q <= x and b;
  end process;
end architecture;
