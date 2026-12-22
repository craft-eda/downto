-- For a scalar signal actual, an in or inout port needs the actual's
-- subtype to be compatible with its own, and an out, inout or buffer port
-- its own subtype to be compatible with the actual's (LRM 14.3.5): each
-- bound of a non-null range belongs to the other subtype (5.2.1); the
-- direction does not matter. DT0436 marks each failing association. GHDL
-- 6.1.0 rejects each bad_ instance kept alone and accepts the file without
-- them; NVC 1.23.1 accepts every instance, which the text does not allow.
-- Instances that share an unresolved actual through ports of mode out,
-- inout, buffer or linkage are its sources, which DT0458 reports (6.4.2.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s07 : integer range 0 to 7
-- CHECK-NEXT:   signal b1 : integer range 0 to 7
-- CHECK-NEXT:   signal s70 : integer range 7 downto 0
-- CHECK-NEXT:   signal b2 : integer range 7 downto 0
-- CHECK-NEXT:   signal o1 : integer range 0 to 15
-- CHECK-NEXT:   signal o2 : integer range 0 to 15
-- CHECK-NEXT:   signal o3 : integer range 0 to 15
-- CHECK-NEXT:   signal o4 : integer range 0 to 15
-- CHECK-NEXT:   signal o5 : integer range 0 to 15
-- CHECK-NEXT:   signal b4 : integer range 0 to 15
-- CHECK-NEXT:   signal b5 : integer range 0 to 15
-- CHECK-NEXT:   signal b3 : integer range 0 to 7
-- CHECK-NEXT:   signal b6 : integer range 0 to 7
-- CHECK-NEXT:   signal s03 : integer range 0 to 3
-- CHECK-NEXT:   signal b7 : integer range 0 to 3
-- CHECK-NEXT:   signal s12 : integer range 1 to 2
-- CHECK-NEXT:   signal sint : integer
-- CHECK-NEXT:   ok_same: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:     port b : inout integer range 0 to 7
-- CHECK-NEXT:   ok_direction: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:     port b : inout integer range 0 to 7
-- CHECK-NEXT:   ok_narrow_in: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:     port b : inout integer range 0 to 7
-- CHECK-NEXT:   bad_in: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:     port b : inout integer range 0 to 7
-- CHECK-NEXT:   bad_out: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:     port b : inout integer range 0 to 7
-- CHECK-NEXT:   bad_inout_wide: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:     port b : inout integer range 0 to 7
-- CHECK-NEXT:   bad_inout_narrow: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:     port b : inout integer range 0 to 7
-- CHECK-NEXT: t.vhd:372..393: error[DT0458]: signal o5 is not resolved and has 2 sources: port o of instance bad_inout_wide and port o of instance bad_inout_narrow (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:956..958: note: a source
-- CHECK-NEXT: t.vhd:1033..1035: note: a source
-- CHECK-NEXT: t.vhd:413..433: error[DT0458]: signal b6 is not resolved and has 2 sources: port b of instance bad_in and port b of instance bad_out (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:821..823: note: a source
-- CHECK-NEXT: t.vhd:890..892: note: a source
-- CHECK-NEXT: t.vhd:801..805: error[DT0436]: the actual's subtype integer is incompatible with the subtype integer range 0 to 7 of in port i (LRM 14.3.5, 5.2.1) (in instance :top:bad_in)
-- CHECK-NEXT: t.vhd:880..883: error[DT0436]: the subtype integer range 0 to 3 of out port o is incompatible with the actual's subtype integer range 1 to 2 (LRM 14.3.5, 5.2.1) (in instance :top:bad_out)
-- CHECK-NEXT: t.vhd:965..967: error[DT0436]: the actual's subtype integer range 0 to 15 is incompatible with the subtype integer range 0 to 7 of inout port b (LRM 14.3.5, 5.2.1) (in instance :top:bad_inout_wide)
-- CHECK-NEXT: t.vhd:1042..1044: error[DT0436]: the subtype integer range 0 to 7 of inout port b is incompatible with the actual's subtype integer range 0 to 3 (LRM 14.3.5, 5.2.1) (in instance :top:bad_inout_narrow)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (
    i : in natural range 0 to 7 := 0;
    o : out integer range 0 to 3;
    b : inout integer range 0 to 7);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s07, b1 : natural range 0 to 7;
  signal s70, b2 : integer range 7 downto 0;
  signal o1, o2, o3, o4, o5, b4, b5 : integer range 0 to 15;
  signal b3, b6 : integer range 0 to 7;
  signal s03, b7 : integer range 0 to 3;
  signal s12 : integer range 1 to 2;
  signal sint : integer;
begin
  ok_same : entity work.leaf port map (i => s07, o => o1, b => b1);
  ok_direction : entity work.leaf port map (i => s70, o => o2, b => b2);
  ok_narrow_in : entity work.leaf port map (i => s03, o => o3, b => b3);
  bad_in : entity work.leaf port map (i => sint, o => o4, b => b6);
  bad_out : entity work.leaf port map (i => s07, o => s12, b => b6);
  bad_inout_wide : entity work.leaf port map (i => s07, o => o5, b => b4);
  bad_inout_narrow : entity work.leaf port map (i => s07, o => o5, b => b7);
end architecture;
