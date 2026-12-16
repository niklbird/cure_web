// Hover help: how long the pointer must rest on a tool before its description appears.
export const HELP_DELAY_MS = 2000

// Short descriptions shown when hovering over a tool.
export const HELP = {
  newTab: 'Open another ASN.1 object in a new tab: Upload a file, paste data or pick an example.',
  closeTab: 'Close this tab.',
  runTestCase: 'Send the current object to the CURE test service and run it as an RPKI test case.',
  showReports: 'Show the reports of the test cases you have run in this session.',
  undo: 'Undo your last edit.',
  redo: 'Redo the last edit you undid.',
  verify: 'Check the object\'s signatures, validity dates and certificate chain.',
  expandAll: 'Expand every node in the tree.',
  collapseAll: 'Collapse every node in the tree.',
  tools: 'Advanced tools for editing the object.',
  keyLoader: 'Load a key file (PEM or DER) and insert its bytes into the selected node or the public key field.',
  addExtension: 'Add an X.509 extension to the certificate.',
  simpleMode: 'Simple view: The values as a flat list and the most common tools.',
  expertMode: 'Expert view: Longer name tags and all available tools.',
  export: 'Download the current object in a format of your choice.',
  exportFormat: {
    binary: 'Download the raw encoded bytes (.bin).',
    base64: 'Download the object as Base64 text.',
    json: 'Download the parsed tree as JSON.',
    repository: 'Download the object as an RPKI repository archive (.tar.gz).',
  } as Record<string, string>,
  treeNode: 'Double-click to edit this node. Right-click for more options.',
  feedback: 'Suggest a feature or send feedback, by GitHub issue or email.',
  share: 'Get a link that opens this object in CURE for someone else.',
} as const
