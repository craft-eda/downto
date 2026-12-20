-- RUN: downto lex %s | FileCheck %s
-- Vertical tab and form feed are format effectors that end a line comment.
-- hiddenentity shown is end;
-- pagepackage p is end;
-- CHECK: 113..122 Comment
-- CHECK-NEXT: 122..123 Whitespace
-- CHECK-NEXT: Entity entity
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier shown
-- CHECK: Semicolon ;
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Comment
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Package package
