-- The association of a local port with the entity's port is checked as an
-- association of a signal actual (LRM 14.3.5): too few elements is DT0433,
-- too many the warning DT0437, and a scalar subtype that is not compatible
-- DT0436 (LRM 5.2.1), each at the local port, with the instance's path.
-- Instances that share an unresolved actual through ports of mode out,
-- inout, buffer or linkage are its sources, which DT0458 reports (6.4.2.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal k : natural
-- CHECK-NEXT:   short: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port n : in natural
-- CHECK-NEXT:     port o : out integer
-- CHECK-NEXT:   long: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port n : in natural
-- CHECK-NEXT:     port o : out integer
-- CHECK-NEXT: t.vhd:240..250: error[DT0433]: the actual of port d lacks elements of the port: 4 elements in the port and 3 in its actual (LRM 14.3.5) (in instance :top:short)
-- CHECK-NEXT: t.vhd:240..250: warning[DT0437]: port d has fewer elements than its actual: 4 elements in the port and 8 in its actual; indices 3 downto 0 of the actual are not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:long)
-- CHECK-NEXT: t.vhd:259..266: error[DT0436]: the actual's subtype integer is incompatible with the subtype natural of in port n (LRM 14.3.5, 5.2.1) (in instance :top:long)
-- CHECK-NEXT: t.vhd:259..266: error[DT0436]: the actual's subtype integer is incompatible with the subtype natural of in port n (LRM 14.3.5, 5.2.1) (in instance :top:short)
-- CHECK-NEXT: t.vhd:276..283: error[DT0436]: the subtype integer of out port o is incompatible with the actual's subtype natural (LRM 14.3.5, 5.2.1) (in instance :top:long)
-- CHECK-NEXT: t.vhd:276..283: error[DT0436]: the subtype integer of out port o is incompatible with the actual's subtype natural (LRM 14.3.5, 5.2.1) (in instance :top:short)
-- CHECK-NEXT: t.vhd:353..360: error[DT0458]: signal k is not resolved and has 2 sources: port o of instance short and port o of instance long (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:426..427: note: a source
-- CHECK-NEXT: t.vhd:475..476: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit_vector(3 downto 0); n : in natural; o : out integer);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit_vector; n : in integer; o : out natural);
  end component;
  signal s : bit_vector(7 downto 0);
  signal k : natural;
begin
  short : leaf port map (d => s(2 downto 0), n => 1, o => k);
  long : leaf port map (d => s, n => 1, o => k);
end architecture;
