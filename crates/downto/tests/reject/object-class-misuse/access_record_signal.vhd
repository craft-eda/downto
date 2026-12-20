entity dma_queue is
end entity dma_queue;

architecture model of dma_queue is
  type descriptor;
  type descriptor_ptr is access descriptor;
  type descriptor is record
    src, dst : natural;
    length   : positive;
    link     : descriptor_ptr;
  end record;
  type queue_state is record
    head, tail : descriptor_ptr;
    depth      : natural;
  end record;
  signal pending : queue_state;
begin
  feed : process is
    variable q : queue_state := (null, null, 0);
  begin
    for i in 0 to 3 loop
      q.head := new descriptor'(src => i * 64, dst => 512 + i * 64, length => 64, link => q.head);
      q.depth := q.depth + 1;
    end loop;
    report "queued " & integer'image(q.depth) & " descriptors";
    wait;
  end process feed;
end architecture model;
