-- A signal actual with more elements than its port is legal: 14.3.5 asks
-- only for a match of each element of the port, and each element of the
-- port is associated with its match from the left (6.5.7.1, 9.2.3). The
-- rest of the actual is unconnected, which DT0437 warns of, naming it; the
-- design elaborates with exit status 0.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s4 : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal t4 : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal u4 : bit_vector(0 to 3)
-- CHECK-NEXT:   signal s5 : bit_vector(4 downto 0)
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(2 downto 0)
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity d
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   v: work.leaf(a)
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(2 downto 0)
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity d
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   w: work.leaf(a)
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(2 downto 0)
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity d
-- CHECK-NEXT:       drives q
-- CHECK-NEXT: t.vhd:370..372: warning[DT0437]: port d has fewer elements than its actual: 3 elements in the port and 4 in its actual; index 0 of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:u)
-- CHECK-NEXT: t.vhd:379..381: warning[DT0437]: port q has fewer elements than its actual: 3 elements in the port and 4 in its actual; index 0 of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:u)
-- CHECK-NEXT: t.vhd:422..424: warning[DT0437]: port d has fewer elements than its actual: 3 elements in the port and 4 in its actual; index 3 of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:v)
-- CHECK-NEXT: t.vhd:431..433: warning[DT0437]: port q has fewer elements than its actual: 3 elements in the port and 4 in its actual; index 3 of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:v)
-- CHECK-NEXT: t.vhd:474..476: warning[DT0437]: port d has fewer elements than its actual: 3 elements in the port and 5 in its actual; indices 1 downto 0 of the actual are not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:w)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit_vector(2 downto 0); q : out bit_vector(2 downto 0));
end entity;
architecture a of leaf is
begin
  q <= d;
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s4, t4 : bit_vector(3 downto 0);
  signal u4 : bit_vector(0 to 3);
  signal s5 : bit_vector(4 downto 0);
begin
  u : entity work.leaf port map (d => s4, q => t4);
  v : entity work.leaf port map (d => u4, q => u4);
  w : entity work.leaf port map (d => s5, q => s5(4 downto 2));
end architecture;
