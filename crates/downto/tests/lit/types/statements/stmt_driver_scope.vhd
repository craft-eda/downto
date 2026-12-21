-- A procedure outside a process drives its own signal parameter, also
-- from a procedure nested in it, and passes it on; a procedure declared
-- in a process drives any signal (LRM 10.5.2.2).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  procedure raise (signal s : out bit);
end package;
package body p is
  procedure raise (signal s : out bit) is
    procedure inner is begin s <= '1'; end procedure;
  begin
    inner;
  end procedure;
end package body;
entity e is
end;
architecture a of e is
  signal busy : bit;
  procedure mark (signal done : inout bit) is
  begin
    done <= '1';
    work.p.raise(done);
  end procedure;
begin
  process
    procedure local is begin busy <= '1'; end procedure;
  begin
    local;
    mark(busy);
    wait;
  end process;
end;
