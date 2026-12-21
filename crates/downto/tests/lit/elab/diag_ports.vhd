-- Port associations (LRM 14.3.5): a signal actual must have a matching
-- element for each element of the port (DT0433), and an actual with more
-- elements fails the first update of the port (14.7.3.4, DT0433); an
-- expression actual, or the default of an unassociated port of mode in,
-- must belong to the port's subtype (DT0401). An unconstrained port takes
-- its index ranges from its actual, a slice keeping its own (5.3.2.2 e 3).
-- Kept one bad_ instance at a time, NVC 1.23.1 and GHDL 6.1.0 reject each.
-- Without them NVC accepts the file; GHDL rejects the default of port e in
-- ok_slice although e is associated there, which the text does not allow
-- (14.3.5 evaluates a default only for an unassociated port).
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
-- CHECK-NEXT:   bad_slice: work.leaf(a)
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
-- CHECK-NEXT:   bad_default: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(2 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(1 to 2)
-- CHECK-NEXT: t.vhd:175..181: error[DT0401]: value of length 4 does not match the length 3 of bit_vector (in instance :top:bad_default)
-- CHECK-NEXT: t.vhd:549..551: error[DT0433]: the actual of port d has no matching element for each element of the port: 4 elements in the port and 3 in its actual (LRM 14.3.5) (in instance :top:bad_in)
-- CHECK-NEXT: t.vhd:625..627: error[DT0433]: the actual of port q has no matching element for each element of the port: 4 elements in the port and 3 in its actual (LRM 14.3.5) (in instance :top:bad_out)
-- CHECK-NEXT: t.vhd:818..820: error[DT0433]: port d has no matching element for each element of its actual: 3 elements in the port and 4 in its actual, so the first update of their values fails (LRM 14.7.3.4) (in instance :top:bad_slice)
-- CHECK-NEXT: t.vhd:969..976: error[DT0401]: value of length 5 does not match the length 4 of bit_vector (in instance :top:bad_expr)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 4);
  port (
    d : in bit_vector(w - 1 downto 0);
    q : out bit_vector(w - 1 downto 0);
    e : in bit_vector(w - 1 downto 0) := "0000";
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
  bad_slice : entity work.leaf generic map (3) port map (d => s4, q => s3, e => s3, r => s3);
  ok_expr : entity work.leaf port map (d => "1010", q => open, r => "1");
  bad_expr : entity work.leaf port map (d => "10101", q => open, r => "1");
  bad_default : entity work.leaf generic map (3) port map (d => s3, q => s3, r => s2);
end architecture;
