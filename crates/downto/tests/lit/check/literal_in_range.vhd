package p is
  type T is range 0 to 7;
  constant c : T := 3;
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 59..60 Literal : T@20
