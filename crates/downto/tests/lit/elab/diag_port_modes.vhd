-- A linkage port has no effective value (LRM 14.7.3.3), so an actual
-- with more elements than the port fails no update (14.7.3.4 does not
-- apply). A null range is compatible with any subtype (5.2.1), so a
-- signal of a null subtype as the actual of a scalar port of mode in is
-- no DT0436; that the signal has no value at initialisation is a limit of
-- this slice. A record actual with a longer element than the port fails the
-- first update (14.7.3.4, DT0433), and a buffer port needs its subtype
-- compatible with the actual's (14.3.5, DT0436).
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
-- CHECK-NEXT:   bad_record: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port l : linkage bit_vector(2 downto 0)
-- CHECK-NEXT:     port p : in pair
-- CHECK-NEXT:     port f : buffer integer range 0 to 7
-- CHECK-NEXT:   bad_buffer: work.leaf(a)
-- CHECK-NEXT:     port i : in integer range 0 to 7
-- CHECK-NEXT:     port l : linkage bit_vector(2 downto 0)
-- CHECK-NEXT:     port p : in pair
-- CHECK-NEXT:     port f : buffer integer range 0 to 7
-- CHECK-NEXT: t.vhd:924..926: error[DT0433]: port p lacks elements of its actual: element b: 2 elements in the port and 3 in its actual, so the first update of their values fails (LRM 14.7.3.4) (in instance :top:bad_record)
-- CHECK-NEXT: t.vhd:1003..1005: error[DT0436]: the subtype integer range 0 to 7 of buffer port f is incompatible with the actual's subtype integer range 1 to 2 (LRM 14.3.5, 5.2.1) (in instance :top:bad_buffer)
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
  bad_record : entity work.leaf port map (l => s3, p => r3, f => f7);
  bad_buffer : entity work.leaf port map (l => s3, p => r2, f => f2);
end architecture;
