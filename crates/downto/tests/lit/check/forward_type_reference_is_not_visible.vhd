package p is
  subtype x is y;
  subtype y is x;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:28..29: error[DT0300]: type is not visible here
