-- An attribute specification and a protected type body declare nothing, so
-- the attribute and the protected type are the only declarations of their
-- names (LRM 7.2, 5.6.3). A resolution function name must denote a function
-- (LRM 6.3, 4.6).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 104..107 cap -> work.e(a).cap@attribute
-- CHECK: 156..159 cap -> work.e(a).cap@attribute
-- CHECK: 353..360 counter -> work.e(a).counter@type
-- CHECK: 425..429 pick -> work.e(a).pick@function
-- CHECK: 481..482 c -> work.e(a).c@constant
-- CHECK: e.vhd:481..482: error[DT0218]: c denotes constant c, not a resolution function
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  attribute cap : integer;
  signal s : bit;
  attribute cap of s : signal is 4;
  constant k : integer := s'cap;
  type counter is protected
    procedure inc;
  end protected;
  type counter is protected body
    procedure inc is
    begin
    end procedure;
  end protected body;
  shared variable sv : counter;
  function pick (v : bit_vector) return bit;
  subtype good is pick bit;
  constant c : integer := 1;
  subtype bad is c bit;
begin
end architecture;
