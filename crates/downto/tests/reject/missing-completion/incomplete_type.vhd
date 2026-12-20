entity free_list_model is
  generic (BLOCKS : positive := 8);
  port (
    alloc   : in  bit;
    give_back : in  bit;
    free    : out natural range 0 to BLOCKS
  );
end entity free_list_model;

architecture model of free_list_model is
  type block_node;
  type block_ptr is access block_node;
  type free_node;
  type free_ptr is access free_node;
  type free_node is record
    index : natural;
    next_node : free_ptr;
  end record;
begin
  track : process (alloc, give_back) is
    variable head  : free_ptr := null;
    variable count : natural range 0 to BLOCKS := BLOCKS;
  begin
    if alloc'event and alloc = '1' and count > 0 then
      count := count - 1;
    elsif give_back'event and give_back = '1' and count < BLOCKS then
      head := new free_node'(index => count, next_node => head);
      count := count + 1;
    end if;
    free <= count;
  end process track;
end architecture model;
