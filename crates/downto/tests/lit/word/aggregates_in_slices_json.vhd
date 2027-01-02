-- The JSON form gives each aggregate its subtype, here one for each iteration: the
-- index range of the slice that it is assigned to (WS-9, WS-13, LRM 9.3.3.3).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,"design":{"format":"downto-design","version":6}
-- CHECK-SAME: "types":[{"base":{"declared":3},"mark":null,"kind":{"array":{"indexes":[{"type":1,"range":{"static":[1,"downto",0]}}],"element":0}}},{"base":{"declared":3},"mark":null,"kind":{"array":{"indexes":[{"type":1,"range":{"static":[3,"downto",2]}}],"element":0}}}],"states":[]
-- CHECK-SAME: {"type":5,"kind":{"design":{"aggregate":[{"choices":["others"],"value":0}]}},"span":[1,196,209],"call":null}
-- CHECK-SAME: {"type":6,"kind":{"design":{"aggregate":[{"choices":["others"],"value":0}]}},"span":[1,196,209],"call":null}
-- CHECK-SAME: "part":[{"slice":[3,"downto",2]}]},"type":6,"kind":{"assign":{"data":2}}
-- CHECK-SAME: "part":[{"slice":[1,"downto",0]}]},"type":5,"kind":{"assign":{"data":1}}
-- FILE: t.vhd
entity top is
  port (a : in bit; y : out bit_vector(3 downto 0));
end entity;
architecture rtl of top is
begin
  process (all)
  begin
    for i in 0 to 1 loop
      y(i * 2 + 1 downto i * 2) <= (others => a);
    end loop;
  end process;
end architecture;
