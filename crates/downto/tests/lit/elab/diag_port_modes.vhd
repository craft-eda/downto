-- A null range is compatible with any subtype (LRM 5.2.1), so a signal of
-- a null subtype as the actual of a scalar port of mode in is no DT0436;
-- that the signal has no value at initialisation is a limit of this slice.
-- An actual with more elements than its port, of any mode, also in a
-- record element, is legal: each element of the port is associated with
-- its match (6.5.7.1) and the rest stays unconnected, a warning (DT0437).
-- A buffer port needs its subtype compatible with the actual's (14.3.5,
-- DT0436).
-- Instances that share an unresolved actual through ports of mode out,
-- inout, buffer or linkage are its sources, which DT0458 reports (6.4.2.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal sn : integer range 10 to 9
-- CHECK-NEXT:   signal s3 : bit_vector(2 downto 0)
-- CHECK-NEXT:   signal s4 : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal r2 : pair
-- CHECK-NEXT:   signal r3 : pair
-- CHECK-NEXT:   signal f7 : integer range 0 to 7
-- CHECK-NEXT:   signal f2 : integer range 1 to 2
-- CHECK-NEXT:   ok_linkage: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port l : linkage bit_vector(2 downto 0)
-- CHECK-NEXT:     port p : in pair
-- CHECK-NEXT:     port f : buffer integer range 0 to 7
-- CHECK-NEXT:   null_actual: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port l : linkage bit_vector(2 downto 0)
-- CHECK-NEXT:     port p : in pair
-- CHECK-NEXT:     port f : buffer integer range 0 to 7
-- CHECK-NEXT:   long_record: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port l : linkage bit_vector(2 downto 0)
-- CHECK-NEXT:     port p : in pair
-- CHECK-NEXT:     port f : buffer integer range 0 to 7
-- CHECK-NEXT:   bad_buffer: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port l : linkage bit_vector(2 downto 0)
-- CHECK-NEXT:     port p : in pair
-- CHECK-NEXT:     port f : buffer integer range 0 to 7
-- CHECK-NEXT: t.vhd:486..508: error[DT0458]: signal s3 is not resolved and has 3 sources: port l of instance null_actual, port l of instance long_record and port l of instance bad_buffer (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:845..847: note: a source
-- CHECK-NEXT: t.vhd:916..918: note: a source
-- CHECK-NEXT: t.vhd:986..988: note: a source
-- CHECK-NEXT: t.vhd:654..674: error[DT0458]: signal f7 is not resolved and has 3 sources: port f of instance ok_linkage, port f of instance null_actual and port f of instance long_record (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:783..785: note: a source
-- CHECK-NEXT: t.vhd:863..865: note: a source
-- CHECK-NEXT: t.vhd:934..936: note: a source
-- CHECK-NEXT: t.vhd:765..767: warning[DT0437]: port l has fewer elements than its actual: 3 elements in the port and 4 in its actual; index 0 of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:ok_linkage)
-- CHECK-NEXT: t.vhd:925..927: warning[DT0437]: port p has fewer elements than its actual: 2 elements in element b of the port and 3 in element b of its actual; index 3 of element b of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:long_record)
-- CHECK-NEXT: t.vhd:1004..1006: error[DT0436]: the subtype integer range 0 to 7 of buffer port f is incompatible with the actual's subtype integer range 1 to 2 (LRM 14.3.5, 5.2.1) (in instance :top:bad_buffer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  type pair is record
    a : bit_vector;
    b : bit_vector;
  end record;
end package;
use work.pk.all;
entity leaf is
  port (
    i : in natural range 0 to 7 := 0;
    l : linkage bit_vector(2 downto 0);
    p : in pair(a(7 downto 0), b(1 to 2));
    f : buffer integer range 0 to 7);
end entity;
architecture a of leaf is
begin
end architecture;
use work.pk.all;
entity top is
end entity;
architecture rtl of top is
  signal sn : integer range 10 to 9;
  signal s3 : bit_vector(2 downto 0);
  signal s4 : bit_vector(3 downto 0);
  signal r2 : pair(a(7 downto 0), b(1 to 2));
  signal r3 : pair(a(7 downto 0), b(1 to 3));
  signal f7 : integer range 0 to 7;
  signal f2 : integer range 1 to 2;
begin
  ok_linkage : entity work.leaf port map (l => s4, p => r2, f => f7);
  null_actual : entity work.leaf port map (i => sn, l => s3, p => r2, f => f7);
  long_record : entity work.leaf port map (l => s3, p => r3, f => f7);
  bad_buffer : entity work.leaf port map (l => s3, p => r2, f => f2);
end architecture;
