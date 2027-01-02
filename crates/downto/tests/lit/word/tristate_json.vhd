-- The JSON form of a driver that is 'Z' on some paths: the enable, the data and the off
-- value of each run of elements (WS-10, WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,"design":{"format":"downto-design","version":5}
-- CHECK-SAME: "items":[{"process":0,"target":{"of":{"object":2},"part":[{"index":[1]}]},"type":2,"kind":{"tristate":{"enable":7,"data":4,"off":"high_impedance"}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: [2,173,210]]},{"process":0,"target":{"of":{"object":2},"part":[{"index":[0]}]},"type":2,"kind":{"assign":{"data":8}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: [2,173,210]]}],
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (en, d : in std_logic; b : out std_logic_vector(1 downto 0));
end entity;
architecture rtl of top is
begin
  b <= 'Z' & d when en = '1' else "00";
end architecture;
