library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity adder_tree is
  generic (N : positive := 8; W : positive := 8);
  port (
    clk : in  std_ulogic;
    x   : in  std_ulogic_vector(N * W - 1 downto 0);
    sum : out unsigned(W + 3 downto 0)
  );
end entity;

architecture rtl of adder_tree is
  type level_t is array (0 to 2 * N - 1) of unsigned(W + 3 downto 0);
  signal node : level_t;
begin
  leaves: for i in 0 to N - 1 generate
    node(N + i) <= resize(unsigned(x((i + 1) * W - 1 downto i * W)), W + 4);
  end generate leaves;

  inner: for i in N - 1 downto 1 generate
    registered: if i < N / 2 generate
      process (clk) is
      begin
        if rising_edge(clk) then
          node(i) <= node(2 * i) + node(2 * i + 1);
        end if;
      end process;
    else combinational: generate
      node(i) <= node(2 * i) + node(2 * i + 1);
    end combinational;
    end generate registered;
  end generate inner;

  sum <= node(1);
end architecture;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ArchitectureBody@286..987
-- CHECK: ConcurrentStatements@423..969
-- CHECK: ForGenerate@423..559
-- CHECK: GenerateStatementBody@464..536
-- CHECK: ConcurrentStatements@464..536
-- CHECK: ConcurrentSimpleSignalAssignment@464..536
-- CHECK: ForGenerate@563..950
-- CHECK: GenerateStatementBody@607..928
-- CHECK: ConcurrentStatements@607..928
-- CHECK: IfGenerate@607..928
-- CHECK: IfGenerateBranch@619..795
-- CHECK: GenerateStatementBody@647..795
-- CHECK: ConcurrentStatements@647..795
-- CHECK: ProcessStatement@647..795
-- CHECK: IfGenerateBranch@800..899
-- CHECK: GenerateStatementBody@835..899
-- CHECK: ConcurrentStatements@835..876
-- CHECK: ConcurrentSimpleSignalAssignment@835..876
-- CHECK: ConcurrentSimpleSignalAssignment@954..969
