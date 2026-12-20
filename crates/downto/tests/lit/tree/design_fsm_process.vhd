library ieee;
use ieee.std_logic_1164.all;

entity traffic is
  port (
    clk, rst : in  std_ulogic;
    car      : in  std_ulogic;
    lights   : out std_ulogic_vector(2 downto 0)
  );
end entity traffic;

architecture rtl of traffic is
  type state_t is (red, red_amber, green, amber);
  signal state, next_state : state_t;
  signal timer : natural range 0 to 15;
begin
  regs: process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state <= red;
        timer <= 0;
      elsif state /= next_state then
        state <= next_state;
        timer <= 0;
      else
        timer <= timer + 1;
      end if;
    end if;
  end process regs;

  logic: process (all) is
  begin
    next_state <= state;
    case state is
      when red =>
        if car = '1' and timer > 3 then
          next_state <= red_amber;
        end if;
      when red_amber =>
        next_state <= green;
      when green =>
        if timer = 15 then
          next_state <= amber;
        end if;
      when amber =>
        next_state <= red;
    end case;
  end process logic;

  with state select
    lights <= "100" when red,
              "110" when red_amber,
              "001" when green,
              "010" when amber;
end architecture rtl;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ArchitectureBody@208..1260
-- CHECK: ConcurrentStatements@375..1238
-- CHECK: ProcessStatement@375..671
-- CHECK: SequentialStatements@410..651
-- CHECK: IfStatement@410..651
-- CHECK: IfBranch@410..639
-- CHECK: SequentialStatements@441..639
-- CHECK: IfStatement@441..639
-- CHECK: IfBranch@441..500
-- CHECK: SequentialStatements@467..500
-- CHECK: SimpleSignalAssignment@467..480
-- CHECK: SimpleSignalAssignment@489..500
-- CHECK: IfBranch@507..586
-- CHECK: SequentialStatements@546..586
-- CHECK: SimpleSignalAssignment@546..566
-- CHECK: SimpleSignalAssignment@575..586
-- CHECK: IfBranch@593..625
-- CHECK: SequentialStatements@606..625
-- CHECK: SimpleSignalAssignment@606..625
-- CHECK: ProcessStatement@675..1087
-- CHECK: SequentialStatements@711..1066
-- CHECK: SimpleSignalAssignment@711..731
-- CHECK: CaseStatement@736..1066
-- CHECK: CaseStatementAlternative@756..858
-- CHECK: SequentialStatements@776..858
-- CHECK: IfStatement@776..858
-- CHECK: IfBranch@776..842
-- CHECK: SequentialStatements@818..842
-- CHECK: SimpleSignalAssignment@818..842
-- CHECK: CaseStatementAlternative@865..911
-- CHECK: SequentialStatements@891..911
-- CHECK: SimpleSignalAssignment@891..911
-- CHECK: CaseStatementAlternative@918..1005
-- CHECK: SequentialStatements@940..1005
-- CHECK: IfStatement@940..1005
-- CHECK: IfBranch@940..989
-- CHECK: SequentialStatements@969..989
-- CHECK: SimpleSignalAssignment@969..989
-- CHECK: CaseStatementAlternative@1012..1052
-- CHECK: SequentialStatements@1034..1052
-- CHECK: SimpleSignalAssignment@1034..1052
-- CHECK: ConcurrentSelectedSignalAssignment@1091..1238
