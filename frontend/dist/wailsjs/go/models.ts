export namespace main {
	
	export class FileInfo {
	    kind: string;
	    name: string;
	    pages: number;
	    title: string;
	    author: string;
	    text: string;
	    variant: string;
	    has_pdf: boolean;
	    size: number;
	
	    static createFrom(source: any = {}) {
	        return new FileInfo(source);
	    }
	
	    constructor(source: any = {}) {
	        if ('string' === typeof source) source = JSON.parse(source);
	        this.kind = source["kind"];
	        this.name = source["name"];
	        this.pages = source["pages"];
	        this.title = source["title"];
	        this.author = source["author"];
	        this.text = source["text"];
	        this.variant = source["variant"];
	        this.has_pdf = source["has_pdf"];
	        this.size = source["size"];
	    }
	}

}

