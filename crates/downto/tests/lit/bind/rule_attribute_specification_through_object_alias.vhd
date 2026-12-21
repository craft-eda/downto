-- An attribute specification may name an object through an alias of it
-- (LRM 7.2), directly or through an alias of an alias, and then decorates
-- the object: s'lat and s'pin read after it have a value. Read before such
-- a specification, the attribute is used too early; an alias of another
-- signal decorates that one, not s. GHDL 6.1.0 accepts every read after
-- its specification; NVC 1.23.1 rejects each, e'lat included.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:229..232: error[DT0213]: r is decorated with attribute lat only after this use
-- CHECK-NEXT: e.vhd:598..601: error[DT0206]: no attribute specification gives t attribute pin
-- CHECK-NOT: error
-- FILE: e.vhd
entity al is
end entity;
architecture a of al is
  attribute lat : natural;
  attribute pin : natural;
  signal s, r, t, u : bit;
  alias e is s;
  alias e2 is e;
  alias er is r;
  alias eu is u;
  constant early : natural := r'lat;
  attribute lat of e : signal is 1;
  attribute pin of e2 : signal is 2;
  attribute lat of er : signal is 3;
  attribute pin of eu : signal is 4;
  constant s_lat : natural := s'lat;
  constant s_pin : natural := s'pin;
  constant r_lat : natural := r'lat;
  constant e_lat : natural := e'lat;
  constant u_pin : natural := u'pin;
  constant t_pin : natural := t'pin;
begin
end architecture;
