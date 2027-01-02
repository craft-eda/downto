-- The JSON form of an assignment to a slice with bounds that are not static (WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,
-- CHECK-SAME: "kind":{"update":{"base":0,"part":[{"slice":{"dynamic":{"bounds":{"left":4,"direction":"downto","right":2}}}}],"value":1}}
-- CHECK-SAME: ,"items":[{"process":0,"target":{"of":{"object":2},"part":[]},"type":4,"kind":{"assign":{"data":5}}
-- FILE: t.vhd
entity top is
  port (n : in integer range 0 to 1; d : in bit_vector(1 downto 0); q : out bit_vector(3 downto 0));
end entity;
architecture rtl of top is
begin
  process (all)
  begin
    q <= "0000";
    q(n + 1 downto n) <= d;
  end process;
end architecture;
