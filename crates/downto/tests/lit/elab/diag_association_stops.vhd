-- An instance whose association has an error elaborates nothing beneath
-- it, as one whose generic has no value: what lies beneath would repeat
-- the error, or, in a recursive design whose recursion the error breaks,
-- never end.
-- RUN: not downto elab --top work.node t.vhd 2>&1 | FileCheck %s
-- CHECK: node: work.node(a)
-- CHECK-NEXT:   generic level : natural = 0
-- CHECK-NEXT:   port x : in bit_vector(0 downto 0)
-- CHECK-NEXT:   more: if generate, alternative 1
-- CHECK-NEXT:     child: work.node(a)
-- CHECK-NEXT:       generic level : natural = 1
-- CHECK-NEXT:       port x : in bit_vector(1 downto 0)
-- CHECK-NEXT:       statements: not elaborated, its association has an error
-- CHECK-NEXT: t.vhd:254..255: error[DT0433]: the actual of port x lacks elements of the port: 2 elements in the port and 1 in its actual (LRM 14.3.5) (in instance :node:more:child)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity node is
  generic (level : natural := 0);
  port (x : in bit_vector(2 ** level - 1 downto 0));
end entity;
architecture a of node is
begin
  more : if level < 3 generate
    child : entity work.node generic map (level => level + 1) port map (x => x);
  end generate;
end architecture;
