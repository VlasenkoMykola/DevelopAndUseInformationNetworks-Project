let $db = null;

async function loadDatabase() {
  try {
    const response = await fetch('/backend/fstree');

    if (!response.ok) {
      throw new Error(`HTTP error! Status: ${response.status}`);
    }

    const data = await response.json();
    $db = data;

    console.log('Database loaded successfully:', $db);
  } catch (error) {
    console.error('Failed to load database:', error);
  }
}
await loadDatabase();
