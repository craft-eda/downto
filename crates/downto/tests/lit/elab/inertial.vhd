-- An actual with inertial, or an expression that is not globally static,
-- is associated through an anonymous signal of the port's own subtype
-- (LRM 6.5.6.3, 14.3.5): the association needs no check, and the value
-- the signal later takes is checked when it is assigned. The actual still
-- gives the index ranges an unconstrained port leaves open (5.3.2.2 e 3).
-- The same signals associated directly are errors (DT0436, DT0433).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal sint : integer
-- CHECK-NEXT:   signal s3 : bit_vector(2 downto 0)
-- CHECK-NEXT:   ok_inertial: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(2 downto 0)
-- CHECK-NEXT:   ok_expr: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(2 downto 0)
-- CHECK-NEXT:   bad_signal: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port r : in bit_vector(2 downto 0)
-- CHECK-NEXT: t.vhd:531..535: error[DT0436]: the actual's subtype integer is incompatible with the subtype integer range 0 to 7 of in port i (LRM 14.3.5, 5.2.1) (in instance :top:bad_signal)
-- CHECK-NEXT: t.vhd:542..544: error[DT0433]: the actual of port d lacks elements of the port: 4 elements in the port and 3 in its actual (LRM 14.3.5) (in instance :top:bad_signal)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (
    i : in natural range 0 to 7;
    d : in bit_vector(3 downto 0);
    r : in bit_vector);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal sint : integer := 0;
  signal s3 : bit_vector(2 downto 0);
begin
  ok_inertial : entity work.leaf port map (i => inertial sint, d => inertial s3, r => inertial s3);
  ok_expr : entity work.leaf port map (i => sint + 1, d => s3 & '0', r => s3);
  bad_signal : entity work.leaf port map (i => sint, d => s3, r => s3);
end architecture;
