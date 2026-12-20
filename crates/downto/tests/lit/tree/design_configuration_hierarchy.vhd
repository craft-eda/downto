entity cell is
  port (a : in bit; y : out bit);
end entity;
architecture fast of cell is
begin
  y <= not a;
end architecture;
architecture slow of cell is
begin
  y <= not a after 2 ns;
end architecture;

entity row is
  port (a : in bit_vector(0 to 3); y : out bit_vector(0 to 3));
end entity;
architecture structural of row is
  component cell is
    port (a : in bit; y : out bit);
  end component;
begin
  cols: for i in 0 to 3 generate
    u: cell port map (a => a(i), y => y(i));
  end generate cols;
end architecture;

entity top is
end entity;
architecture structural of top is
  component row is
    port (a : in bit_vector(0 to 3); y : out bit_vector(0 to 3));
  end component;
  signal s0, s1, s2 : bit_vector(0 to 3);
begin
  r0: row port map (s0, s1);
  r1: row port map (a => s1, y => s2);
end architecture;

configuration top_cfg of top is
  for structural
    for r0 : row
      use entity work.row(structural);
      for structural
        for cols(0 to 1)
          for u : cell use entity work.cell(fast); end for;
        end for;
        for cols(2 to 3)
          for u : cell use entity work.cell(slow); end for;
        end for;
      end for;
    end for;
    for others : row
      use entity work.row(structural);
      for structural
        for cols
          for all : cell use entity work.cell(fast); end for;
        end for;
      end for;
    end for;
  end for;
end configuration top_cfg;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: EntityDeclaration@0..60
-- CHECK: ArchitectureBody@61..127
-- CHECK: ArchitectureBody@128..205
-- CHECK: EntityDeclaration@207..296
-- CHECK: ArchitectureBody@297..526
-- CHECK: ForGenerate@412..508
-- CHECK: ComponentInstantiation@447..487
-- CHECK: EntityDeclaration@528..553
-- CHECK: ArchitectureBody@554..823
-- CHECK: ComponentInstantiation@740..766
-- CHECK: ComponentInstantiation@769..805
-- CHECK: ConfigurationDeclaration@825..1425
-- CHECK: BlockConfiguration@859..1398
-- CHECK: BlockSpecification@863..873
-- CHECK: ComponentConfiguration@878..1182
-- CHECK: BindingIndication@897..928
-- CHECK: EntityAspect@901..928
-- CHECK: BlockConfiguration@936..1169
-- CHECK: BlockSpecification@940..950
-- CHECK: BlockConfiguration@959..1052
-- CHECK: BlockSpecification@963..975
-- CHECK: ComponentConfiguration@986..1035
-- CHECK: BindingIndication@999..1025
-- CHECK: EntityAspect@1003..1025
-- CHECK: BlockConfiguration@1061..1154
-- CHECK: BlockSpecification@1065..1077
-- CHECK: ComponentConfiguration@1088..1137
-- CHECK: BindingIndication@1101..1127
-- CHECK: EntityAspect@1105..1127
-- CHECK: ComponentConfiguration@1187..1387
-- CHECK: BindingIndication@1210..1241
-- CHECK: EntityAspect@1214..1241
-- CHECK: BlockConfiguration@1249..1374
-- CHECK: BlockSpecification@1253..1263
-- CHECK: BlockConfiguration@1272..1359
-- CHECK: BlockSpecification@1276..1280
-- CHECK: ComponentConfiguration@1291..1342
-- CHECK: BindingIndication@1306..1332
-- CHECK: EntityAspect@1310..1332
