-- Port associations (LRM 14.3.5): every element of the port needs a
-- matching element in a signal actual (DT0433), and an expression actual
-- must belong to the port's subtype (DT0401). A signal actual with more
-- elements is legal: each element of the port is associated with its match
-- (6.5.7.1), and the rest of the actual stays unconnected, a warning
-- (DT0437, long_slice). An unconstrained port takes its index ranges from
-- its actual, a slice keeping its own (5.3.2.2 e 3). Defaults are in
-- diag_port_default.vhd.
-- Instances that share an unresolved actual through ports of mode out,
-- inout, buffer or linkage are its sources, which DT0458 reports (6.4.2.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s4 : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal s3 : bit_vector(2 downto 0)
-- CHECK-NEXT:   signal s2 : bit_vector(1 to 2)
-- CHECK-NEXT:   ok_whole: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(2 downto 0)
-- CHECK-NEXT:   bad_in: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(2 downto 0)
-- CHECK-NEXT:   bad_out: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(2 downto 0)
-- CHECK-NEXT:   ok_slice: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(2 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(3 downto 1)
-- CHECK-NEXT:   long_slice: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(2 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(2 downto 0)
-- CHECK-NEXT:   ok_expr: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(0 to 0)
-- CHECK-NEXT:   bad_expr: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(0 to 0)
-- CHECK-NEXT: t.vhd:345..367: error[DT0458]: signal s4 is not resolved and has 2 sources: port q of instance ok_whole and port q of instance bad_in (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:501..503: note: a source
-- CHECK-NEXT: t.vhd:567..569: note: a source
-- CHECK-NEXT: t.vhd:383..405: error[DT0458]: signal s3 is not resolved and has 3 sources: port q of instance bad_out, port q of instance ok_slice and port q of instance long_slice (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:634..636: note: a source
-- CHECK-NEXT: t.vhd:730..732: note: a source
-- CHECK-NEXT: t.vhd:837..839: note: a source
-- CHECK-NEXT: t.vhd:558..560: error[DT0433]: the actual of port d lacks elements of the port: 4 elements in the port and 3 in its actual (LRM 14.3.5) (in instance :top:bad_in)
-- CHECK-NEXT: t.vhd:634..636: error[DT0433]: the actual of port q lacks elements of the port: 4 elements in the port and 3 in its actual (LRM 14.3.5) (in instance :top:bad_out)
-- CHECK-NEXT: t.vhd:828..830: warning[DT0437]: port d has fewer elements than its actual: 3 elements in the port and 4 in its actual; index 0 of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:long_slice)
-- CHECK-NEXT: t.vhd:979..986: error[DT0401]: value of length 5 does not match the length 4 of bit_vector (in instance :top:bad_expr)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 4);
  port (
    d : in bit_vector(w - 1 downto 0);
    q : out bit_vector(w - 1 downto 0);
    e : in bit_vector(w - 1 downto 0) := (others => '0');
    r : in bit_vector);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s4 : bit_vector(3 downto 0);
  signal s3 : bit_vector(2 downto 0);
  signal s2 : bit_vector(1 to 2);
begin
  ok_whole : entity work.leaf port map (d => s4, q => s4, r => s3);
  bad_in : entity work.leaf port map (d => s3, q => s4, r => s3);
  bad_out : entity work.leaf port map (d => s4, q => s3, r => s3);
  ok_slice : entity work.leaf generic map (3) port map (d => s4(2 downto 0), q => s3, e => s3, r => s4(3 downto 1));
  long_slice : entity work.leaf generic map (3) port map (d => s4, q => s3, e => s3, r => s3);
  ok_expr : entity work.leaf port map (d => "1010", q => open, r => "1");
  bad_expr : entity work.leaf port map (d => "10101", q => open, r => "1");
end architecture;
