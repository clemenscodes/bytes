# The capacity

`Capacity` is the count of bytes a blob reserves memory for. `Blob::from(Capacity::from(length))` is an
empty blob that grows to that length without a second allocation.
