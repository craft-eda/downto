-- A generic whose value has an error is unknown, explained by the error of
-- elaboration itself and not by a second diagnostic (DS-12, LRM 5.2.3).
-- RUN: not downto design --top work.top -g depth=0 t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: error, [[CODE:DT[0-9]+]]: [[MESSAGE:.*]] at t.vhd:
-- CHECK: generic depth : type {{[0-9]+}} = unknown 0 at
-- CHECK: error{{\[}}[[CODE]]]: [[MESSAGE]]
-- CHECK-NOT: DT0600
-- FILE: t.vhd
entity top is
  generic (
    depth : positive := 4);
end entity;
architecture rtl of top is
begin
end architecture;
