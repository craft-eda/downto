-- RUN: downto lex %s | FileCheck %s
-- Extended identifiers keep spaces, punctuation and doubled backslashes.
architecture \rtl/v2\ of \top-level\ is
  signal \bus[0]\, \a\\b\ : bit;
begin
  \out port\ <= \bus[0]\ and \a\\b\;
end architecture \rtl/v2\;
-- CHECK: Architecture architecture
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: ExtendedIdentifier \rtl/v2\
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Of of
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: ExtendedIdentifier \top-level\
-- CHECK: ExtendedIdentifier \bus[0]\
-- CHECK-NEXT: Comma ,
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: ExtendedIdentifier \a\\b\
-- CHECK: ExtendedIdentifier \out port\
-- CHECK: LessEqual <=
-- CHECK: And and
-- CHECK: ExtendedIdentifier \rtl/v2\
-- CHECK-NEXT: Semicolon ;
