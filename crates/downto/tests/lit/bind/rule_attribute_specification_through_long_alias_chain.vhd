-- An attribute specification through a chain of aliases of any length
-- decorates the object the last alias denotes (LRM 6.6.1, 7.2), so s'lat
-- after it has a value. NVC 1.23.1 rejects both reads, as it rejects every
-- attribute specified through an alias; GHDL 6.1.0 accepts s'lat and
-- rejects e20'lat, as it rejects a read through an alias of an alias.
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.al entity e.vhd
-- CHECK-NOT: error
-- FILE: e.vhd
entity al is
end entity;
architecture a of al is
  attribute lat : natural;
  signal s : bit;
  alias e0 is s;
  alias e1 is e0;
  alias e2 is e1;
  alias e3 is e2;
  alias e4 is e3;
  alias e5 is e4;
  alias e6 is e5;
  alias e7 is e6;
  alias e8 is e7;
  alias e9 is e8;
  alias e10 is e9;
  alias e11 is e10;
  alias e12 is e11;
  alias e13 is e12;
  alias e14 is e13;
  alias e15 is e14;
  alias e16 is e15;
  alias e17 is e16;
  alias e18 is e17;
  alias e19 is e18;
  alias e20 is e19;
  attribute lat of e20 : signal is 1;
  constant s_lat : natural := s'lat;
  constant e_lat : natural := e20'lat;
begin
end architecture;
