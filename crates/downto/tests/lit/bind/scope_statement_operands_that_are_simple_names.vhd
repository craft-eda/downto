-- Operands of wait, assert, report, if, while, case, return and procedure
-- calls that are bare names resolve as values, as for exit and next.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal clk, ok : boolean;
  constant msg : string := "m";
  constant sev : severity_level := note;
  constant t : time := 1 ns;
  function g(done : boolean) return boolean is
  begin
    return done;
  end function;
begin
  assert ok report msg severity sev;
  process
    variable done : boolean;
    variable sel : integer;
  begin
    wait until done;
    wait on clk until done for t;
    wait for t;
    assert done report msg severity sev;
    report msg severity sev;
    if done then
      null;
    elsif ok then
      null;
    end if;
    lp : while done loop
      exit;
    end loop lp;
    case sel is
      when others => null;
    end case;
    done := g(done);
  end process;
end architecture;
