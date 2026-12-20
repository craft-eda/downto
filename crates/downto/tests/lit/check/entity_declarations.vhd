entity e is
  constant w : integer := 4;
  constant x : integer := w;
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 38..39 Literal : integer
-- CHECK-NEXT: 67..68 Reference : integer
