-- RUN: downto lex %s | FileCheck %s
-- Identifiers containing reserved words, and reserved words in extended form.
entity end_of_frame is
  port (signal_in : in bit; \signal\ : out bit; IF_0 : in bit);
end entity end_of_frame;
-- CHECK: Entity entity
-- CHECK: Identifier end_of_frame
-- CHECK: Port port
-- CHECK: Identifier signal_in
-- CHECK: In in
-- CHECK: ExtendedIdentifier \signal\
-- CHECK: Out out
-- CHECK: Identifier IF_0
-- CHECK: End end
-- CHECK: Entity entity
-- CHECK: Identifier end_of_frame
