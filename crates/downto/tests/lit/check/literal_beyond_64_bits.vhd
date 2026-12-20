package p is
  constant c : integer := 9223372036854775807;
  constant d : integer := 9223372036854775808;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:86..105: error[DT0103]: integer outside supported signed 64-bit range
