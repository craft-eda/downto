-- --std accepts bundled or none.
-- RUN: not --status 2 downto units --std=2008 e.vhd 2>&1 | FileCheck %s
-- CHECK: downto: --std takes bundled or none, not 2008
-- FILE: e.vhd
entity e is
end;
