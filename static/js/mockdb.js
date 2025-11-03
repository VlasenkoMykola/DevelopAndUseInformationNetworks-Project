// Mock data: folders & files (IDs are simple strings)
const db = {
    folders: {
	root: { id:'root', name:'My Drive', parent:null, children:['proj','media','docs'], owner:'me', shared:false },
	proj: { id:'proj', name:'Projects', parent:'root', children:['apollo','zephyr'], owner:'me', shared:true },
	apollo: { id:'apollo', name:'Apollo Launch', parent:'proj', children:['design'], owner:'me', shared:true },
	design: { id:'design', name:'Design', parent:'apollo', children:[], owner:'me', shared:false },
	zephyr: { id:'zephyr', name:'Zephyr', parent:'proj', children:[], owner:'me', shared:false },
	media: { id:'media', name:'Media', parent:'root', children:[], owner:'me', shared:false },
	docs: { id:'docs', name:'Documents', parent:'root', children:[], owner:'me', shared:false },
	sharedroot: { id:'sharedroot', name:'Shared with me', parent:null, children:['team'], owner:'others', shared:true },
	team: { id:'team', name:'Team Handbooks', parent:'sharedroot', children:[], owner:'Design Team', shared:true },
    },
    files: {
	f1: { id:'f1', name:'Roadmap Q4.md', ext:'doc', size: 42_000, folder:'apollo', owner:'Alex', modified:'2025-09-12T10:20:00Z' },
	f2: { id:'f2', name:'Budget.xlsx', ext:'sheet', size: 380_000, folder:'apollo', owner:'Jordan', modified:'2025-10-01T08:05:00Z' },
	f3: { id:'f3', name:'Deck.pptx', ext:'slide', size: 2_100_000, folder:'apollo', owner:'Sam', modified:'2025-10-15T14:10:00Z' },
	f4: { id:'f4', name:'Design Spec.pdf', ext:'pdf', size: 980_000, folder:'design', owner:'Taylor', modified:'2025-09-22T11:00:00Z' },
	f5: { id:'f5', name:'Logo.png', ext:'img', size: 240_000, folder:'media', owner:'Alex', modified:'2025-09-30T09:00:00Z' },
	f6: { id:'f6', name:'Archive.zip', ext:'zip', size: 12_400_000, folder:'media', owner:'Alex', modified:'2025-08-02T12:00:00Z' },
	f7: { id:'f7', name:'Notes.txt', ext:'doc', size: 9_200, folder:'docs', owner:'Me', modified:'2025-10-04T18:20:00Z' },
	f8: { id:'f8', name:'Team Handbook.pdf', ext:'pdf', size: 1_400_000, folder:'team', owner:'Design Team', modified:'2025-06-12T07:00:00Z' },
    }
};
