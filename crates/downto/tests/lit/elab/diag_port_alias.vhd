-- An object alias of a signal as a port actual denotes the signal, seen
-- with the alias's own subtype (LRM 6.6.2 c): the subtype of the slice it
-- names, or its subtype indication with the object's index ranges where
-- the indication leaves them open. It is checked like the signal (14.3.5,
-- DT0433, DT0436) and gives an unconstrained port its index ranges (5.3.2.2
-- e 3), also through an alias of an alias or a slice of an alias.
-- Instances that share an unresolved actual through ports of mode out,
-- inout, buffer or linkage are its sources, which DT0458 reports (6.4.2.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s5 : bit_vector(4 downto 0)
-- CHECK-NEXT:   signal s4 : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal si : integer
-- CHECK-NEXT:   ok_alias: work.leaf(a)
-- CHECK-NEXT:     port v : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port o : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port u : in bit_vector(0 to 4)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:   ok_slice: work.leaf(a)
-- CHECK-NEXT:     port v : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port o : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port u : in bit_vector(1 to 2)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:   bad_in: work.leaf(a)
-- CHECK-NEXT:     port v : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port o : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port u : in bit_vector(4 downto 1)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:   bad_out: work.leaf(a)
-- CHECK-NEXT:     port v : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port o : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port u : in bit_vector(4 downto 1)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:   bad_scalar: work.leaf(a)
-- CHECK-NEXT:     port v : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port o : out bit_vector(3 downto 0)
-- CHECK-NEXT:     port u : in bit_vector(4 downto 0)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT: t.vhd:296..318: error[DT0458]: signal s5(2 downto 1) is not resolved and has 2 sources: port o of instance ok_alias and port o of instance bad_out (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:637..639: note: a source
-- CHECK-NEXT: t.vhd:828..830: note: a source
-- CHECK-NEXT: t.vhd:334..356: error[DT0458]: signal s4 is not resolved and has 3 sources: port o of instance ok_slice, port o of instance bad_in and port o of instance bad_scalar (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:696..698: note: a source
-- CHECK-NEXT: t.vhd:770..772: note: a source
-- CHECK-NEXT: t.vhd:889..891: note: a source
-- CHECK-NEXT: t.vhd:761..763: error[DT0433]: the actual of port v lacks elements of the port: 4 elements in the port and 3 in its actual (LRM 14.3.5) (in instance :top:bad_in)
-- CHECK-NEXT: t.vhd:828..830: error[DT0433]: the actual of port o lacks elements of the port: 4 elements in the port and 3 in its actual (LRM 14.3.5) (in instance :top:bad_out)
-- CHECK-NEXT: t.vhd:907..909: error[DT0436]: the actual's subtype integer is incompatible with the subtype integer range 0 to 7 of in port i (LRM 14.3.5, 5.2.1) (in instance :top:bad_scalar)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (
    v : in bit_vector(3 downto 0) := "0000";
    o : out bit_vector(3 downto 0);
    u : in bit_vector;
    i : in natural range 0 to 7 := 0);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s5 : bit_vector(4 downto 0);
  signal s4 : bit_vector(3 downto 0);
  signal si : integer;
  alias a3 : bit_vector(2 downto 0) is s5(2 downto 0);
  alias a4 : bit_vector is s5(4 downto 1);
  alias aa : bit_vector is a4;
  alias av : bit_vector(0 to 4) is s5;
  alias ai : integer is si;
begin
  ok_alias : entity work.leaf port map (v => a4, o => aa, u => av);
  ok_slice : entity work.leaf port map (o => s4, u => av(1 to 2));
  bad_in : entity work.leaf port map (v => a3, o => s4, u => a4);
  bad_out : entity work.leaf port map (o => a3, u => aa);
  bad_scalar : entity work.leaf port map (o => s4, u => s5, i => ai);
end architecture;
